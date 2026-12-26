//! OpenAI-compatible chat-completions adapter implementing `onto_core::ports::Llm`.
//!
//! Design notes:
//! - **Domain-agnostic**: this crate knows nothing about ledger semantics; it
//!   only transports a static `system` prefix plus a variable `user` payload
//!   and returns text with provider-reported token accounting.
//! - **KV-cache friendly**: the caller supplies a byte-identical system prefix;
//!   we never mutate or reorder messages, and the system message is always first.
//! - **Budget-safe**: a conservative worst-case cost is checked against
//!   `max_budget_usd` *before* any HTTP request is issued; actual usage is
//!   charged afterwards from provider-reported token counts.
//! - **No unsafe, no panics on untrusted provider output**: malformed or empty
//!   responses become `PortError::BadOutput`.

#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use onto_core::ports::{Llm, LlmReply, LlmRequest, LlmUsage, PortError};
mod config;
pub use config::{load_config, resolve};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// Default HTTP timeout when `timeout_secs` is absent from config.
const DEFAULT_TIMEOUT_SECS: u64 = 60;
/// Chat-template overhead (role markers, separators) counted against the budget
/// as a conservative upper bound on top of raw prompt bytes.
const CHAT_OVERHEAD_BYTES: u64 = 32;
/// Character budget for error-message body previews.
const BODY_PREVIEW_CHARS: usize = 240;
/// Scale factor between USD and integer micro-USD accounting.
const MICRO_USD_PER_USD: f64 = 1_000_000.0;

fn default_timeout_secs() -> u64 {
    DEFAULT_TIMEOUT_SECS
}

/// Configuration for an OpenAI-compatible chat-completions endpoint.
#[derive(Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    /// Base URL of the API, e.g. `https://api.openai.com/v1` (no trailing slash needed).
    pub base_url: String,
    /// Model identifier sent as `model` in the request payload.
    pub model: String,
    /// Bearer token. An empty/whitespace value disables the adapter (`NotConfigured`).
    pub api_key: String,
    /// Hard ceiling on cumulative spend (USD) for one adapter instance.
    pub max_budget_usd: f64,
    /// USD per 1M input (prompt) tokens.
    pub price_input_per_1m: f64,
    /// USD per 1M output (completion) tokens.
    pub price_output_per_1m: f64,
    /// Upper bound on `max_tokens` for any single request.
    pub max_output_tokens: u32,
    /// Extra top-level JSON keys merged into every request body.
    #[serde(default)]
    pub extra_body: Map<String, Value>,
    /// Global HTTP timeout in seconds.
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            base_url: "https://api.openai.com/v1".to_string(),
            model: "gpt-4o-mini".to_string(),
            api_key: String::new(),
            max_budget_usd: 5.0,
            price_input_per_1m: 0.15,
            price_output_per_1m: 0.60,
            max_output_tokens: 4096,
            extra_body: Map::new(),
            timeout_secs: DEFAULT_TIMEOUT_SECS,
        }
    }
}

impl std::fmt::Debug for LlmConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlmConfig")
            .field("max_output_tokens", &self.max_output_tokens)
            .finish_non_exhaustive()
    }
}

impl LlmConfig {
    pub fn from_env() -> Option<Self> {
        resolve("", "", env_non_empty).ok().flatten()
    }
}

fn env_non_empty(name: &str) -> Option<String> {
    let raw = std::env::var(name).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Adapter for any OpenAI-compatible `POST {base_url}/chat/completions` endpoint.
pub struct OpenAiCompatLlm {
    config: LlmConfig,
    spent_micro_usd: AtomicU64,
}

impl OpenAiCompatLlm {
    /// Create an adapter with zero recorded spend.
    pub fn new(config: LlmConfig) -> Self {
        Self {
            config,
            spent_micro_usd: AtomicU64::new(0),
        }
    }

    /// Borrow the configuration this adapter was built with.
    pub fn config(&self) -> &LlmConfig {
        &self.config
    }

    /// Cumulative actual spend in USD, derived from provider-reported usage.
    pub fn spent_usd(&self) -> f64 {
        self.spent_micro_usd.load(Ordering::Relaxed) as f64 / MICRO_USD_PER_USD
    }

    fn budget_micro_usd(&self) -> f64 {
        let budget = self.config.max_budget_usd * MICRO_USD_PER_USD;
        if budget.is_nan() || budget < 0.0 {
            0.0
        } else {
            budget
        }
    }

    fn effective_max_tokens(&self, requested: u32) -> u32 {
        let cap = self.config.max_output_tokens;
        let chosen = match (requested, cap) {
            (0, configured) => configured,
            (req, 0) => req,
            (req, configured) => req.min(configured),
        };
        chosen.max(1)
    }

    /// Worst-case cost in micro-USD for one call: every prompt byte counted as a
    /// token plus the full allowed output budget. Always an upper bound for
    /// byte-level BPE tokenizers.
    fn worst_case_micro_usd(&self, input_tokens_upper: u64, max_tokens: u32) -> f64 {
        let price_in = sanitize_price(self.config.price_input_per_1m);
        let price_out = sanitize_price(self.config.price_output_per_1m);
        let micro = input_tokens_upper as f64 * price_in + f64::from(max_tokens) * price_out;
        if micro.is_finite() && micro >= 0.0 {
            micro
        } else {
            f64::INFINITY
        }
    }

    fn actual_micro_usd(&self, prompt_tokens: u64, completion_tokens: u64) -> f64 {
        let price_in = sanitize_price(self.config.price_input_per_1m);
        let price_out = sanitize_price(self.config.price_output_per_1m);
        let micro = prompt_tokens as f64 * price_in + completion_tokens as f64 * price_out;
        if micro.is_nan() || micro < 0.0 {
            0.0
        } else {
            micro
        }
    }

    fn reserve_budget(&self, estimate_micro_usd: f64) -> Result<u64, PortError> {
        if !estimate_micro_usd.is_finite() || estimate_micro_usd < 0.0 {
            return Err(PortError::Budget);
        }
        let reserve = estimate_micro_usd.ceil() as u64;
        let budget = self.budget_micro_usd();
        let mut current = self.spent_micro_usd.load(Ordering::Relaxed);
        loop {
            let total = (current as f64) + (reserve as f64);
            if total.is_nan() || total > budget {
                return Err(PortError::Budget);
            }
            let next_val = current.saturating_add(reserve);
            match self.spent_micro_usd.compare_exchange_weak(
                current,
                next_val,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return Ok(reserve),
                Err(next) => current = next,
            }
        }
    }

    fn settle_reservation(&self, reserved: u64, actual_micro: f64) {
        let actual: u64 = if actual_micro.is_nan() || actual_micro <= 0.0 {
            0
        } else if !actual_micro.is_finite() || actual_micro >= u64::MAX as f64 {
            u64::MAX
        } else {
            actual_micro.round() as u64
        };
        let mut current = self.spent_micro_usd.load(Ordering::Relaxed);
        loop {
            let adjusted = current.saturating_sub(reserved).saturating_add(actual);
            match self.spent_micro_usd.compare_exchange_weak(
                current,
                adjusted,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return,
                Err(next) => current = next,
            }
        }
    }

    /// Build the JSON request body. `extra_body` keys are merged first so that
    /// they can never clobber `messages`, `model`, `max_tokens`, `stream`, or cost multipliers (`n`, `best_of`).
    fn build_payload(&self, req: &LlmRequest<'_>, max_tokens: u32) -> Value {
        let mut body = Map::new();
        for (key, value) in &self.config.extra_body {
            if matches!(key.as_str(), "n" | "best_of") {
                continue;
            }
            body.insert(key.clone(), value.clone());
        }
        body.insert(
            "model".to_string(),
            Value::String(self.config.model.clone()),
        );
        body.insert(
            "messages".to_string(),
            json!([
                { "role": "system", "content": req.system },
                { "role": "user", "content": req.user },
            ]),
        );
        body.insert("max_tokens".to_string(), json!(max_tokens));
        body.insert("stream".to_string(), Value::Bool(false));
        Value::Object(body)
    }

    fn post_json(&self, endpoint: &str, payload: &Value) -> Result<(u16, String), PortError> {
        use std::io::Read as _;
        const MAX_LLM_RESPONSE_BYTES: u64 = 4 * 1024 * 1024;
        let timeout = Duration::from_secs(self.config.timeout_secs.max(1));
        let agent_config = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .max_redirects(0)
            .http_status_as_error(false)
            .build();
        let agent = ureq::Agent::new_with_config(agent_config);
        let auth = format!("Bearer {}", self.config.api_key);
        let mut resp = agent
            .post(endpoint)
            .header("Authorization", auth.as_str())
            .header("Content-Type", "application/json")
            .send_json(payload)
            .map_err(|_| PortError::Network("provider request failed".into()))?;
        let status = resp.status().as_u16();
        let mut buf = Vec::new();
        let mut reader = resp.body_mut().as_reader();
        (&mut reader)
            .take(MAX_LLM_RESPONSE_BYTES + 1)
            .read_to_end(&mut buf)
            .map_err(|err| PortError::Network(format!("reading response body failed: {err}")))?;
        if buf.len() as u64 > MAX_LLM_RESPONSE_BYTES {
            return Err(PortError::BadOutput(
                "LLM response exceeded 4 MiB safety cap".into(),
            ));
        }
        let text = String::from_utf8(buf)
            .map_err(|err| PortError::BadOutput(format!("response is not UTF-8: {err}")))?;
        Ok((status, text))
    }
}

impl Llm for OpenAiCompatLlm {
    fn model_id(&self) -> &str {
        &self.config.model
    }

    fn complete(&self, req: &LlmRequest<'_>) -> Result<LlmReply, PortError> {
        self.complete_ex(req).map(|r| r.0)
    }
    fn complete_ex(&self, req: &LlmRequest<'_>) -> Result<(LlmReply, LlmUsage), PortError> {
        if self.config.api_key.trim().is_empty() {
            return Err(PortError::NotConfigured(
                "llm api_key is empty; set DEEPSEEK_API_KEY or OPENAI_API_KEY".to_string(),
            ));
        }

        let max_tokens = self.effective_max_tokens(req.max_output_tokens);
        let input_tokens_upper = (req.system.len() as u64)
            .saturating_add(req.user.len() as u64)
            .saturating_add(CHAT_OVERHEAD_BYTES);
        let worst_case_micro = self.worst_case_micro_usd(input_tokens_upper, max_tokens);
        // Atomic budget reservation prevents concurrent TOCTOU bypass before any socket opens.
        let reserved = self.reserve_budget(worst_case_micro)?;

        let payload = self.build_payload(req, max_tokens);
        let endpoint = format!(
            "{}/chat/completions",
            self.config.base_url.trim_end_matches('/')
        );
        let (status, body) = match self.post_json(&endpoint, &payload) {
            Ok(res) => res,
            Err(e) => {
                self.settle_reservation(reserved, 0.0);
                return Err(e);
            }
        };
        if !(200..300).contains(&status) {
            self.settle_reservation(reserved, 0.0);
            let snippet = preview(&body.replace(&self.config.api_key, "[redacted]"));
            return Err(PortError::Network(format!("HTTP {status}: {snippet}")));
        }

        let parsed = match parse_completion(&body) {
            Ok(p) => p,
            Err(e) => {
                // Provider returned 2xx; still account for usage if reported, else conservative prompt cost.
                let fallback_micro = serde_json::from_str::<Value>(&body)
                    .ok()
                    .and_then(|v| v.get("usage").cloned())
                    .map(|u| {
                        let p = u.get("prompt_tokens").and_then(Value::as_u64).unwrap_or(0);
                        let c = u
                            .get("completion_tokens")
                            .and_then(Value::as_u64)
                            .unwrap_or(0);
                        self.actual_micro_usd(p, c)
                    })
                    .unwrap_or_else(|| self.actual_micro_usd(input_tokens_upper, 0));
                self.settle_reservation(reserved, fallback_micro);
                return Err(e);
            }
        };
        let prompt_tokens = parsed.prompt_tokens;
        let completion_tokens = parsed.completion_tokens;
        let actual_micro = if prompt_tokens == 0 && completion_tokens == 0 {
            // Provider omitted usage block; charge conservative byte estimate.
            self.actual_micro_usd(input_tokens_upper, parsed.text.len() as u64)
        } else {
            self.actual_micro_usd(prompt_tokens, completion_tokens)
        };
        self.settle_reservation(reserved, actual_micro);

        let hit_tokens = parsed.cache_hit_tokens.min(prompt_tokens);
        let miss_tokens = prompt_tokens.saturating_sub(hit_tokens);
        Ok((
            LlmReply {
                text: parsed.text.replace(&self.config.api_key, "[redacted]"),
                truncated: parsed.truncated,
                input_hit_tokens: clamp_u32(hit_tokens),
                input_miss_tokens: clamp_u32(miss_tokens),
                output_tokens: clamp_u32(completion_tokens),
            },
            LlmUsage {
                reasoning_tokens: parsed.reasoning_tokens,
                finish_reason: parsed.finish_reason,
                cost_micro_usd: actual_micro.round() as u64,
            },
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedCompletion {
    reasoning_tokens: u32,
    finish_reason: String,
    text: String,
    truncated: bool,
    prompt_tokens: u64,
    cache_hit_tokens: u64,
    completion_tokens: u64,
}

fn parse_completion(body: &str) -> Result<ParsedCompletion, PortError> {
    let value: Value = serde_json::from_str(body)
        .map_err(|err| PortError::BadOutput(format!("response is not valid JSON: {err}")))?;

    let choice = value
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .ok_or_else(|| PortError::BadOutput("missing choices[0]".to_string()))?;

    let content = choice
        .get("message")
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .ok_or_else(|| {
            PortError::BadOutput("choices[0].message.content is missing or null".to_string())
        })?;
    if content.trim().is_empty() {
        return Err(PortError::BadOutput(
            "choices[0].message.content is empty".to_string(),
        ));
    }

    let truncated = choice.get("finish_reason").and_then(Value::as_str) == Some("length");

    let usage = value.get("usage");
    let prompt_tokens = usage
        .and_then(|u| u.get("prompt_tokens"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let completion_tokens = usage
        .and_then(|u| u.get("completion_tokens"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let direct_hit = usage
        .and_then(|u| u.get("prompt_cache_hit_tokens"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let details_hit = usage
        .and_then(|u| u.get("prompt_tokens_details"))
        .and_then(|details| details.get("cached_tokens"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let cache_hit_tokens = direct_hit.max(details_hit).min(prompt_tokens);

    Ok(ParsedCompletion {
        reasoning_tokens: clamp_u32(
            value
                .pointer("/usage/completion_tokens_details/reasoning_tokens")
                .or_else(|| value.pointer("/usage/reasoning_tokens"))
                .and_then(Value::as_u64)
                .unwrap_or(0),
        ),
        finish_reason: choice
            .get("finish_reason")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        text: content.to_string(),
        truncated,
        prompt_tokens,
        cache_hit_tokens,
        completion_tokens,
    })
}

/// Prices must never produce a negative or silent-NaN cost; NaN is treated as
/// infinitely expensive (budget refusal) and negative prices as free.
fn sanitize_price(price: f64) -> f64 {
    if price.is_nan() {
        f64::INFINITY
    } else if price < 0.0 {
        0.0
    } else {
        price
    }
}

fn clamp_u32(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn preview(body: &str) -> String {
    let mut out = String::new();
    for (index, ch) in body.chars().enumerate() {
        if index >= BODY_PREVIEW_CHARS {
            out.push_str("...");
            break;
        }
        out.push(ch);
    }
    out
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// Deterministic, thread-safe in-memory `Llm` for tests and offline dry runs.
///
/// Replies are popped in FIFO order. Every prompt pair `(system, user)` passed
/// to `complete` is recorded in order for later assertions.
pub struct MockLlm {
    model: String,
    replies: Mutex<VecDeque<Result<LlmReply, PortError>>>,
    prompts: Mutex<Vec<(String, String)>>,
}

impl MockLlm {
    /// Create a mock that serves `replies` in order, then errors with `BadOutput`.
    pub fn new(model: impl Into<String>, replies: Vec<Result<LlmReply, PortError>>) -> Self {
        Self {
            model: model.into(),
            replies: Mutex::new(replies.into()),
            prompts: Mutex::new(Vec::new()),
        }
    }

    /// Convenience constructor: one plain-text successful reply per input slice.
    pub fn from_texts(model: impl Into<String>, texts: &[&str]) -> Self {
        let replies = texts
            .iter()
            .map(|text| {
                Ok(LlmReply {
                    text: (*text).to_string(),
                    truncated: false,
                    input_hit_tokens: 0,
                    input_miss_tokens: 0,
                    output_tokens: 1,
                })
            })
            .collect();
        Self::new(model, replies)
    }

    /// Append another reply to the queue.
    pub fn push_reply(&self, reply: Result<LlmReply, PortError>) {
        lock(&self.replies).push_back(reply);
    }

    /// Number of queued replies not yet consumed.
    pub fn remaining(&self) -> usize {
        lock(&self.replies).len()
    }

    /// All `(system, user)` pairs seen so far, in call order.
    pub fn recorded_prompts(&self) -> Vec<(String, String)> {
        lock(&self.prompts).clone()
    }
}

impl Llm for MockLlm {
    fn model_id(&self) -> &str {
        &self.model
    }

    fn complete(&self, req: &LlmRequest<'_>) -> Result<LlmReply, PortError> {
        {
            let mut prompts = lock(&self.prompts);
            prompts.push((req.system.to_string(), req.user.to_string()));
        }
        let mut replies = lock(&self.replies);
        replies
            .pop_front()
            .unwrap_or_else(|| Err(PortError::BadOutput("mock queue exhausted".to_string())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::io::{ErrorKind, Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::Arc;
    use std::thread::{self, JoinHandle};

    struct CapturedRequest {
        head: String,
        body: String,
    }

    fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
        if needle.is_empty() || needle.len() > haystack.len() {
            return None;
        }
        haystack.windows(needle.len()).position(|w| w == needle)
    }

    fn content_length_of(head: &[u8]) -> usize {
        let text = String::from_utf8_lossy(head);
        for line in text.split("\r\n") {
            let Some((name, value)) = line.split_once(':') else {
                continue;
            };
            if !name.trim().eq_ignore_ascii_case("content-length") {
                continue;
            }
            let Ok(len) = value.trim().parse::<usize>() else {
                continue;
            };
            return len;
        }
        0
    }

    fn read_request(stream: &mut TcpStream) -> CapturedRequest {
        let mut buf: Vec<u8> = Vec::new();
        let mut chunk = [0u8; 1024];
        let mut header_end: Option<usize> = None;
        loop {
            let n = stream.read(&mut chunk).expect("read request");
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
            if header_end.is_none()
                && let Some(pos) = find_subslice(&buf, b"\r\n\r\n")
            {
                header_end = Some(pos + 4);
            }
            if let Some(end) = header_end {
                let expected = content_length_of(&buf[..end]);
                if buf.len() >= end.saturating_add(expected) {
                    break;
                }
            }
        }
        let end = header_end.unwrap_or(buf.len()).min(buf.len());
        let head = String::from_utf8_lossy(&buf[..end]).to_string();
        let body = String::from_utf8_lossy(&buf[end..]).to_string();
        CapturedRequest { head, body }
    }

    /// Serve exactly one request on an ephemeral loopback port.
    fn spawn_server(
        status_line: &'static str,
        response_body: &'static str,
    ) -> (String, JoinHandle<CapturedRequest>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
        let addr = listener.local_addr().expect("local addr");
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept one connection");
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .expect("set read timeout");
            let captured = read_request(&mut stream);
            let content_length = response_body.len();
            let response = format!(
                "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {content_length}\r\nConnection: close\r\n\r\n{response_body}"
            );
            stream
                .write_all(response.as_bytes())
                .expect("write response");
            stream.flush().expect("flush response");
            captured
        });
        (format!("http://{addr}"), handle)
    }

    fn test_config(base_url: &str, max_budget_usd: f64) -> LlmConfig {
        let mut extra_body = Map::new();
        extra_body.insert("thinking".to_string(), json!({ "type": "disabled" }));
        LlmConfig {
            base_url: base_url.to_string(),
            model: "test-model".to_string(),
            api_key: "sk-test".to_string(),
            max_budget_usd,
            price_input_per_1m: 0.30,
            price_output_per_1m: 1.20,
            max_output_tokens: 256,
            extra_body,
            timeout_secs: 5,
        }
    }

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn adapters_are_send_and_sync() {
        assert_send_sync::<OpenAiCompatLlm>();
        assert_send_sync::<MockLlm>();
    }

    #[test]
    fn normal_reply_parses_usage_and_sends_extra_body() {
        let response = r#"{"id":"cmpl-1","choices":[{"index":0,"message":{"role":"assistant","content":"hello world"},"finish_reason":"stop"}],"usage":{"prompt_tokens":100,"completion_tokens":5,"prompt_cache_hit_tokens":40}}"#;
        let (base_url, handle) = spawn_server("200 OK", response);
        let llm = OpenAiCompatLlm::new(test_config(&base_url, 1.0));
        let req = LlmRequest {
            system: "you are a static prefix",
            user: "question?",
            max_output_tokens: 128,
        };

        let reply = llm.complete(&req).expect("completion succeeds");
        assert_eq!(reply.text, "hello world");
        assert!(!reply.truncated);
        assert_eq!(reply.input_hit_tokens, 40);
        assert_eq!(reply.input_miss_tokens, 60);
        assert_eq!(reply.output_tokens, 5);

        let captured = handle.join().expect("server thread");
        let head = captured.head.to_ascii_lowercase();
        assert!(
            captured.head.starts_with("POST /chat/completions HTTP/1.1"),
            "unexpected request line in head: {head}"
        );
        assert!(
            head.contains("authorization: bearer sk-test"),
            "head: {head}"
        );
        assert!(
            head.contains("content-type: application/json"),
            "head: {head}"
        );

        let sent: Value = serde_json::from_str(&captured.body).expect("request body is json");
        assert_eq!(sent["thinking"]["type"].as_str(), Some("disabled"));
        assert_eq!(sent["model"].as_str(), Some("test-model"));
        assert_eq!(sent["max_tokens"].as_u64(), Some(128));
        assert_eq!(sent["stream"].as_bool(), Some(false));
        assert_eq!(sent["messages"][0]["role"].as_str(), Some("system"));
        assert_eq!(
            sent["messages"][0]["content"].as_str(),
            Some("you are a static prefix")
        );
        assert_eq!(sent["messages"][1]["role"].as_str(), Some("user"));
        assert_eq!(sent["messages"][1]["content"].as_str(), Some("question?"));

        // 100 * 0.30 + 5 * 1.20 = 36 micro-USD.
        let spent = llm.spent_usd();
        assert!(
            (spent - 0.000_036).abs() < 1e-12,
            "unexpected spend: {spent}"
        );
    }

    #[test]
    fn cached_tokens_in_prompt_details_are_parsed() {
        let response = r#"{"choices":[{"message":{"content":"ok"},"finish_reason":"stop"}],"usage":{"prompt_tokens":80,"completion_tokens":2,"prompt_tokens_details":{"cached_tokens":30}}}"#;
        let (base_url, handle) = spawn_server("200 OK", response);
        let llm = OpenAiCompatLlm::new(test_config(&base_url, 1.0));
        let req = LlmRequest {
            system: "s",
            user: "u",
            max_output_tokens: 16,
        };

        let reply = llm.complete(&req).expect("completion succeeds");
        assert_eq!(reply.text, "ok");
        assert_eq!(reply.input_hit_tokens, 30);
        assert_eq!(reply.input_miss_tokens, 50);
        assert_eq!(reply.output_tokens, 2);
        handle.join().expect("server thread");
    }

    #[test]
    fn empty_or_null_content_is_bad_output() {
        let req = LlmRequest {
            system: "s",
            user: "u",
            max_output_tokens: 16,
        };

        let empty = r#"{"choices":[{"message":{"role":"assistant","content":""},"finish_reason":"stop"}],"usage":{"prompt_tokens":10,"completion_tokens":0}}"#;
        let (base_url, handle) = spawn_server("200 OK", empty);
        let llm = OpenAiCompatLlm::new(test_config(&base_url, 1.0));
        let err = llm.complete(&req).expect_err("empty content must fail");
        assert!(
            matches!(err, PortError::BadOutput(_)),
            "unexpected: {err:?}"
        );
        // HTTP 200 with usage must still record billed provider prompt tokens (10 * $0.30/1M = 3e-6).
        assert!((llm.spent_usd() - 3e-6).abs() < 1e-9);
        handle.join().expect("server thread");

        let null_content = r#"{"choices":[{"message":{"role":"assistant","content":null},"finish_reason":"stop"}],"usage":{"prompt_tokens":10,"completion_tokens":0}}"#;
        let (base_url, handle) = spawn_server("200 OK", null_content);
        let llm = OpenAiCompatLlm::new(test_config(&base_url, 1.0));
        let err = llm.complete(&req).expect_err("null content must fail");
        assert!(
            matches!(err, PortError::BadOutput(_)),
            "unexpected: {err:?}"
        );
        assert!((llm.spent_usd() - 3e-6).abs() < 1e-9);
        handle.join().expect("server thread");
    }

    #[test]
    fn length_finish_reason_marks_truncated() {
        let response = r#"{"choices":[{"message":{"content":"partial answer"},"finish_reason":"length"}],"usage":{"prompt_tokens":12,"completion_tokens":128}}"#;
        let (base_url, handle) = spawn_server("200 OK", response);
        let llm = OpenAiCompatLlm::new(test_config(&base_url, 1.0));
        let req = LlmRequest {
            system: "s",
            user: "u",
            max_output_tokens: 16,
        };

        let reply = llm.complete(&req).expect("completion succeeds");
        assert_eq!(reply.text, "partial answer");
        assert!(reply.truncated);
        assert_eq!(reply.input_hit_tokens, 0);
        assert_eq!(reply.input_miss_tokens, 12);
        assert_eq!(reply.output_tokens, 128);
        handle.join().expect("server thread");
    }

    #[test]
    fn invalid_json_and_missing_choices_are_bad_output() {
        let req = LlmRequest {
            system: "s",
            user: "u",
            max_output_tokens: 16,
        };

        let (base_url, handle) = spawn_server("200 OK", "not json at all");
        let llm = OpenAiCompatLlm::new(test_config(&base_url, 1.0));
        let err = llm.complete(&req).expect_err("malformed json must fail");
        assert!(
            matches!(err, PortError::BadOutput(_)),
            "unexpected: {err:?}"
        );
        handle.join().expect("server thread");

        let (base_url, handle) = spawn_server("200 OK", r#"{"usage":{}}"#);
        let llm = OpenAiCompatLlm::new(test_config(&base_url, 1.0));
        let err = llm.complete(&req).expect_err("missing choices must fail");
        assert!(
            matches!(err, PortError::BadOutput(_)),
            "unexpected: {err:?}"
        );
        handle.join().expect("server thread");
    }

    #[test]
    fn non_success_status_is_network_error_and_uncharged() {
        let (base_url, handle) = spawn_server(
            "500 Internal Server Error",
            r#"{"error":{"message":"boom"}}"#,
        );
        let llm = OpenAiCompatLlm::new(test_config(&base_url, 1.0));
        let req = LlmRequest {
            system: "s",
            user: "u",
            max_output_tokens: 16,
        };

        let err = llm.complete(&req).expect_err("status 500 must fail");
        match err {
            PortError::Network(message) => {
                assert!(message.contains("500"), "message: {message}");
                assert!(message.contains("boom"), "message: {message}");
            }
            other => panic!("unexpected error: {other:?}"),
        }
        assert_eq!(llm.spent_usd(), 0.0);
        handle.join().expect("server thread");
    }

    #[test]
    fn budget_cap_rejects_before_http() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
        let addr = listener.local_addr().expect("local addr");
        listener.set_nonblocking(true).expect("set nonblocking");

        // 0.1 micro-USD budget: far below the worst-case estimate.
        let mut config = test_config(&format!("http://{addr}"), 0.000_000_1);
        config.max_output_tokens = 256;
        let llm = OpenAiCompatLlm::new(config);
        let req = LlmRequest {
            system: "s",
            user: "u",
            max_output_tokens: 256,
        };

        let err = llm.complete(&req).expect_err("budget must reject");
        assert!(matches!(err, PortError::Budget), "unexpected: {err:?}");
        assert_eq!(llm.spent_usd(), 0.0);

        thread::sleep(Duration::from_millis(50));
        match listener.accept() {
            Err(e) if e.kind() == ErrorKind::WouldBlock => {}
            other => panic!("expected no HTTP connection, got {other:?}"),
        }
    }

    #[test]
    fn budget_is_checked_against_accumulated_spend() {
        let response = r#"{"choices":[{"message":{"content":"ok"},"finish_reason":"stop"}],"usage":{"prompt_tokens":100,"completion_tokens":1}}"#;
        let (base_url, handle) = spawn_server("200 OK", response);
        let mut config = test_config(&base_url, 0.0001);
        config.price_input_per_1m = 1.0;
        config.price_output_per_1m = 1.0;
        config.max_output_tokens = 1;
        let llm = OpenAiCompatLlm::new(config);
        let req = LlmRequest {
            system: "s",
            user: "u",
            max_output_tokens: 1,
        };

        // Worst case: (1 + 1 + 32) * 1.0 + 1 * 1.0 = 35 micro-USD <= 100 micro-USD.
        llm.complete(&req).expect("first call allowed");
        // Actual: 100 * 1.0 + 1 * 1.0 = 101 micro-USD, exceeding the 100 micro-USD cap.
        let spent = llm.spent_usd();
        assert!(
            (spent - 0.000_101).abs() < 1e-12,
            "unexpected spend: {spent}"
        );

        let err = llm
            .complete(&req)
            .expect_err("second call must be rejected");
        assert!(matches!(err, PortError::Budget), "unexpected: {err:?}");
        handle.join().expect("server thread");
    }

    #[test]
    fn empty_api_key_is_not_configured() {
        let mut config = test_config("http://127.0.0.1:1", 1.0);
        config.api_key = "   ".to_string();
        let llm = OpenAiCompatLlm::new(config);
        let req = LlmRequest {
            system: "s",
            user: "u",
            max_output_tokens: 16,
        };

        let err = llm.complete(&req).expect_err("empty key must fail");
        assert!(
            matches!(err, PortError::NotConfigured(_)),
            "unexpected: {err:?}"
        );
        assert_eq!(llm.spent_usd(), 0.0);
    }

    #[test]
    fn extra_body_never_clobbers_messages() {
        let response = r#"{"choices":[{"message":{"content":"hi"},"finish_reason":"stop"}],"usage":{"prompt_tokens":10,"completion_tokens":1}}"#;
        let (base_url, handle) = spawn_server("200 OK", response);
        let mut config = test_config(&base_url, 1.0);
        config
            .extra_body
            .insert("messages".to_string(), json!("clobber-attempt"));
        config
            .extra_body
            .insert("temperature".to_string(), json!(0.2));
        let llm = OpenAiCompatLlm::new(config);
        let req = LlmRequest {
            system: "sys",
            user: "usr",
            max_output_tokens: 16,
        };

        let reply = llm.complete(&req).expect("completion succeeds");
        assert_eq!(reply.text, "hi");

        let captured = handle.join().expect("server thread");
        let sent: Value = serde_json::from_str(&captured.body).expect("request body is json");
        assert!(
            sent["messages"].is_array(),
            "messages must remain an array: {sent}"
        );
        assert_eq!(sent["messages"][0]["content"].as_str(), Some("sys"));
        assert_eq!(sent["temperature"].as_f64(), Some(0.2));
    }

    #[test]
    fn config_deserializes_with_defaults_and_round_trips() {
        let raw = r#"{"base_url":"http://example.invalid","model":"m","api_key":"k","max_budget_usd":1.0,"price_input_per_1m":0.1,"price_output_per_1m":0.2,"max_output_tokens":16}"#;
        let cfg: LlmConfig = serde_json::from_str(raw).expect("deserialize config");
        assert!(cfg.extra_body.is_empty());
        assert_eq!(cfg.timeout_secs, default_timeout_secs());

        let round = serde_json::to_string(&cfg).expect("serialize config");
        let again: LlmConfig = serde_json::from_str(&round).expect("re-deserialize config");
        assert_eq!(again.base_url, cfg.base_url);
        assert_eq!(again.timeout_secs, cfg.timeout_secs);
        assert_eq!(again.max_output_tokens, 16);
    }

    #[test]
    fn mock_llm_is_deterministic_and_records_prompts() {
        let mock = MockLlm::from_texts("mock-1", &["first", "second"]);
        assert_eq!(mock.model_id(), "mock-1");
        assert_eq!(mock.remaining(), 2);

        let req_a = LlmRequest {
            system: "sys-a",
            user: "user-a",
            max_output_tokens: 32,
        };
        let req_b = LlmRequest {
            system: "sys-b",
            user: "user-b",
            max_output_tokens: 32,
        };
        let req_c = LlmRequest {
            system: "sys-c",
            user: "user-c",
            max_output_tokens: 1,
        };

        assert_eq!(mock.complete(&req_a).expect("first reply").text, "first");
        assert_eq!(mock.complete(&req_b).expect("second reply").text, "second");
        let exhausted = mock.complete(&req_c).expect_err("queue exhausted");
        assert!(
            matches!(exhausted, PortError::BadOutput(_)),
            "unexpected: {exhausted:?}"
        );
        assert_eq!(mock.remaining(), 0);

        assert_eq!(
            mock.recorded_prompts(),
            vec![
                ("sys-a".to_string(), "user-a".to_string()),
                ("sys-b".to_string(), "user-b".to_string()),
                ("sys-c".to_string(), "user-c".to_string()),
            ]
        );
    }

    #[test]
    fn mock_llm_propagates_errors_and_is_thread_safe() {
        let mock = MockLlm::new("mock-shared", Vec::new());
        mock.push_reply(Err(PortError::Budget));
        let req = LlmRequest {
            system: "s",
            user: "u",
            max_output_tokens: 1,
        };
        let err = mock.complete(&req).expect_err("queued error surfaces");
        assert!(matches!(err, PortError::Budget), "unexpected: {err:?}");

        let shared = Arc::new(MockLlm::new(
            "mock-shared",
            (0..8)
                .map(|index| {
                    Ok(LlmReply {
                        text: format!("reply-{index}"),
                        truncated: false,
                        input_hit_tokens: 0,
                        input_miss_tokens: 0,
                        output_tokens: 1,
                    })
                })
                .collect(),
        ));

        let mut handles = Vec::new();
        for _ in 0..4 {
            let clone = Arc::clone(&shared);
            handles.push(thread::spawn(move || {
                for _ in 0..2 {
                    let worker_req = LlmRequest {
                        system: "sys",
                        user: "user",
                        max_output_tokens: 1,
                    };
                    let reply = clone.complete(&worker_req).expect("reply available");
                    assert!(reply.text.starts_with("reply-"), "text: {}", reply.text);
                }
            }));
        }
        for handle in handles {
            handle.join().expect("worker thread");
        }
        assert_eq!(shared.recorded_prompts().len(), 8);
        assert_eq!(shared.remaining(), 0);
    }

    #[test]
    fn preview_and_price_sanitization_are_defensive() {
        assert_eq!(preview("short"), "short");
        let long: String = "x".repeat(BODY_PREVIEW_CHARS + 10);
        let trimmed = preview(&long);
        assert!(trimmed.ends_with("..."));
        assert_eq!(trimmed.chars().count(), BODY_PREVIEW_CHARS + 3);

        assert!(sanitize_price(f64::NAN).is_infinite());
        assert_eq!(sanitize_price(-1.0), 0.0);
        assert_eq!(sanitize_price(0.5), 0.5);
        assert_eq!(clamp_u32(u64::MAX), u32::MAX);
        assert_eq!(clamp_u32(7), 7);
    }
}
