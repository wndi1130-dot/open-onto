#![forbid(unsafe_code)]
//! Domain-agnostic ingestion: URL policy, HTML→markdown extraction, web fetching with
//! redirect/rate/size controls, local file reading, and a MediaWiki `Search` port.

use std::collections::HashMap;
use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use onto_core::ports::{Fetch, Fetched, PortError, Search, SearchHit};

/// Configuration for ingestion helpers.
#[derive(Debug, Clone)]
pub struct IngestConfig {
    pub user_agent: String,
    pub timeout_secs: u64,
    pub max_bytes: usize,
    pub min_delay_ms: u64,
    pub allow_private_net_for_tests: bool,
    pub respect_robots: bool,
    pub max_fetches: usize,
}

impl Default for IngestConfig {
    fn default() -> Self {
        Self {
            user_agent: "open-onto/0.1 (+https://github.com/open-onto)".into(),
            timeout_secs: 20,
            max_bytes: 8 * 1024 * 1024,
            min_delay_ms: 250,
            allow_private_net_for_tests: false,
            respect_robots: true,
            max_fetches: 200,
        }
    }
}

/// Parse `Disallow:` path prefixes applicable to `*` or `agent_token` in a `robots.txt` body.
pub fn parse_robots_disallow(robots_txt: &str, agent_token: &str) -> Vec<String> {
    let token = agent_token
        .split('/')
        .next()
        .unwrap_or(agent_token)
        .trim()
        .to_ascii_lowercase();
    let mut disallowed = Vec::new();
    let mut active_group = false;
    let mut saw_rule_in_group = false;
    for raw_line in robots_txt.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            active_group = false;
            saw_rule_in_group = false;
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        if key == "user-agent" {
            if saw_rule_in_group {
                active_group = false;
                saw_rule_in_group = false;
            }
            let ua = val.to_ascii_lowercase();
            if ua == "*" || (!token.is_empty() && ua == token) {
                active_group = true;
            }
        } else if key == "disallow" {
            saw_rule_in_group = true;
            if active_group && !val.is_empty() {
                disallowed.push(val.to_string());
            }
        } else if key == "allow" {
            saw_rule_in_group = true;
        }
    }
    disallowed
}

const MAX_REDIRECTS: usize = 5;

// ───────────────────────── URL policy ─────────────────────────

/// Validate a URL for fetching: only http/https, no local/private targets unless allowed.
pub fn check_url_policy(raw_url: &str, allow_private: bool) -> Result<url::Url, PortError> {
    let url =
        url::Url::parse(raw_url).map_err(|e| PortError::Refused(format!("invalid url: {e}")))?;
    match url.scheme() {
        "http" | "https" => {}
        s => return Err(PortError::Refused(format!("scheme not allowed: {s}"))),
    }
    let host = url
        .host_str()
        .ok_or_else(|| PortError::Refused("url has no host".into()))?;
    let host_l = host.to_ascii_lowercase();
    if !allow_private
        && (host_l == "localhost"
            || host_l.ends_with(".localhost")
            || host_l.ends_with(".local")
            || host_l.ends_with(".internal"))
    {
        return Err(PortError::Refused(format!("host not allowed: {host}")));
    }
    // Literal IP: check directly; otherwise resolve.
    let port = url.port_or_known_default().unwrap_or(80);
    let addrs: Vec<IpAddr> = if let Ok(ip) = host.parse::<IpAddr>() {
        vec![ip]
    } else {
        let host_for_resolve = host.to_string();
        (host_for_resolve.as_str(), port)
            .to_socket_addrs()
            .map_err(|e| PortError::Network(format!("resolve {host}: {e}")))?
            .map(|sa| sa.ip())
            .collect()
    };
    if addrs.is_empty() {
        return Err(PortError::Network(format!("no addresses for {host}")));
    }
    if !allow_private {
        for ip in &addrs {
            if is_forbidden_ip(*ip) {
                return Err(PortError::Refused(format!(
                    "address not allowed for {host}: {ip}"
                )));
            }
        }
    }
    Ok(url)
}

fn is_forbidden_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_forbidden_v4(v4),
        IpAddr::V6(v6) => is_forbidden_v6(v6),
    }
}

fn is_forbidden_v4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || (o[0] == 100 && (64..=127).contains(&o[1])) // CGNAT 100.64/10
        || (o[0] == 0)
}

fn is_forbidden_v6(ip: Ipv6Addr) -> bool {
    if ip.is_loopback() || ip.is_unspecified() || ip.is_multicast() {
        return true;
    }
    let seg = ip.segments();
    // ULA fc00::/7
    if (seg[0] & 0xfe00) == 0xfc00 {
        return true;
    }
    // Link-local fe80::/10
    if (seg[0] & 0xffc0) == 0xfe80 {
        return true;
    }
    let embedded_v4 = Ipv4Addr::new(
        (seg[6] >> 8) as u8,
        (seg[6] & 0xff) as u8,
        (seg[7] >> 8) as u8,
        (seg[7] & 0xff) as u8,
    );
    // IPv4-mapped ::ffff:a.b.c.d
    if seg[0] == 0 && seg[1] == 0 && seg[2] == 0 && seg[3] == 0 && seg[4] == 0 && seg[5] == 0xffff {
        return is_forbidden_v4(embedded_v4);
    }
    // IPv4-translated ::ffff:0:a.b.c.d
    if seg[0] == 0 && seg[1] == 0 && seg[2] == 0 && seg[3] == 0 && seg[4] == 0xffff && seg[5] == 0 {
        return is_forbidden_v4(embedded_v4);
    }
    // IPv4-compatible ::a.b.c.d (deprecated ::/96)
    if seg[0] == 0 && seg[1] == 0 && seg[2] == 0 && seg[3] == 0 && seg[4] == 0 && seg[5] == 0 {
        return is_forbidden_v4(embedded_v4);
    }
    // NAT64 well-known prefix 64:ff9b::/96 and local-use 64:ff9b:1::/48
    if seg[0] == 0x0064
        && seg[1] == 0xff9b
        && ((seg[2] == 0 && seg[3] == 0 && seg[4] == 0 && seg[5] == 0) || seg[2] == 0x0001)
    {
        return is_forbidden_v4(embedded_v4);
    }
    false
}

// ───────────────────────── HTML extraction ─────────────────────────

/// Extract main content as markdown using `dom_smoothie::Readability`, with a
/// tag-stripping fallback when the engine fails or yields too little text.
pub fn extract_html_to_markdown(html: &str, url: &str) -> (Option<String>, String) {
    let cfg = dom_smoothie::Config {
        text_mode: dom_smoothie::TextMode::Markdown,
        ..Default::default()
    };
    if let Ok(mut readability) = dom_smoothie::Readability::new(html, Some(url), Some(cfg))
        && let Ok(article) = readability.parse()
    {
        let title = if article.title.trim().is_empty() {
            None
        } else {
            Some(article.title.clone())
        };
        let text = article.text_content.to_string();
        if text.trim().chars().count() >= 40 {
            return (title, text);
        }
    }
    (None, strip_tags(html))
}

/// Clean tag-stripping fallback: drops script/style/noscript content, collapses whitespace.
fn strip_tags(html: &str) -> String {
    let bytes = html.as_bytes();
    let mut out = String::with_capacity(html.len() / 2);
    let mut i = 0usize;
    let mut skip_depth: u32 = 0;
    let mut skip_tag: Option<String> = None;

    while i < bytes.len() {
        if bytes[i] == b'<'
            && let Some(rel_end) = html[i..].find('>')
        {
            let tag = &html[i + 1..i + rel_end];
            let name: String = tag
                .trim_start_matches('/')
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect::<String>()
                .to_ascii_lowercase();
            let closing = tag.starts_with('/');
            let self_closing = tag.ends_with('/');
            let is_raw = matches!(name.as_str(), "script" | "style" | "noscript");
            if is_raw {
                if !closing && !self_closing {
                    skip_depth += 1;
                    skip_tag = Some(name.clone());
                } else if closing {
                    skip_depth = skip_depth.saturating_sub(1);
                    if skip_depth == 0 {
                        skip_tag = None;
                    }
                }
            }
            if skip_depth == 0 {
                // Insert separators for block-ish tags.
                if matches!(
                    name.as_str(),
                    "p" | "br"
                        | "div"
                        | "li"
                        | "tr"
                        | "h1"
                        | "h2"
                        | "h3"
                        | "h4"
                        | "h5"
                        | "h6"
                        | "section"
                        | "article"
                        | "header"
                        | "footer"
                        | "nav"
                ) {
                    out.push('\n');
                }
            }
            i += rel_end + 1;
            continue;
        }
        if skip_depth == 0 && skip_tag.is_none() {
            match bytes[i] {
                b'\r' | b'\n' | b'\t' => out.push(' '),
                _ => {
                    // Append char safely.
                    if bytes[i] < 0x80 {
                        out.push(bytes[i] as char);
                        i += 1;
                        continue;
                    } else {
                        let ch = html[i..].chars().next().unwrap_or(' ');
                        out.push(ch);
                        i += ch.len_utf8();
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    collapse_ws(&out)
}

fn collapse_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_space = false;
    let mut prev_nl = false;
    for ch in s.chars() {
        if ch == ' ' || ch == '\t' {
            if !prev_space && !prev_nl {
                out.push(' ');
            }
            prev_space = true;
            prev_nl = false;
        } else if ch == '\n' {
            if !prev_nl {
                out.push('\n');
            }
            prev_nl = true;
            prev_space = false;
        } else {
            out.push(ch);
            prev_space = false;
            prev_nl = false;
        }
    }
    out.trim().to_string()
}

/// Strip HTML tags from a short string (used for search snippets).
fn strip_inline_tags(s: &str) -> String {
    strip_tags(s).replace('\n', " ").trim().to_string()
}

// ───────────────────────── Web fetching ─────────────────────────

/// HTTP fetcher with per-host rate limiting, manual redirect handling, robots.txt respect,
/// fetch cap, and streaming size caps.
pub struct WebFetcher {
    pub config: IngestConfig,
    last_host_hit: Mutex<HashMap<String, Instant>>,
    robots_cache: Mutex<HashMap<String, Vec<String>>>,
    fetch_count: AtomicUsize,
}

#[derive(Debug, Clone)]
struct SafeResolver {
    allow_private: bool,
}

impl ureq::unversioned::resolver::Resolver for SafeResolver {
    fn resolve(
        &self,
        uri: &ureq::http::Uri,
        config: &ureq::config::Config,
        timeout: ureq::unversioned::transport::NextTimeout,
    ) -> Result<ureq::unversioned::resolver::ResolvedSocketAddrs, ureq::Error> {
        let addrs = ureq::unversioned::resolver::DefaultResolver::default()
            .resolve(uri, config, timeout)?;
        if !self.allow_private {
            if let Some(host) = uri.host() {
                let host_l = host.to_ascii_lowercase();
                if host_l == "localhost"
                    || host_l.ends_with(".localhost")
                    || host_l.ends_with(".local")
                    || host_l.ends_with(".internal")
                {
                    return Err(ureq::Error::HostNotFound);
                }
            }
            if addrs.iter().any(|sa| is_forbidden_ip(sa.ip())) {
                return Err(ureq::Error::HostNotFound);
            }
        }
        Ok(addrs)
    }
}

impl WebFetcher {
    pub fn new(config: IngestConfig) -> Self {
        Self {
            config,
            last_host_hit: Mutex::new(HashMap::new()),
            robots_cache: Mutex::new(HashMap::new()),
            fetch_count: AtomicUsize::new(0),
        }
    }

    pub fn fetches_used(&self) -> usize {
        self.fetch_count.load(Ordering::Relaxed)
    }

    fn check_robots(&self, agent: &ureq::Agent, url: &url::Url) -> Result<(), PortError> {
        if !self.config.respect_robots || self.config.allow_private_net_for_tests {
            return Ok(());
        }
        let origin = format!(
            "{}://{}{}",
            url.scheme(),
            url.host_str().unwrap_or_default(),
            url.port().map_or_else(String::new, |p| format!(":{p}"))
        );
        let disallowed = {
            let guard = self.robots_cache.lock().unwrap_or_else(|e| e.into_inner());
            guard.get(&origin).cloned()
        };
        let rules = match disallowed {
            Some(r) => r,
            None => {
                let robots_url = format!("{origin}/robots.txt");
                let fetched_rules = match agent
                    .get(&robots_url)
                    .header("User-Agent", &self.config.user_agent)
                    .call()
                {
                    Ok(mut resp) if resp.status().as_u16() == 200 => {
                        let mut buf = Vec::new();
                        let mut reader = resp.body_mut().as_reader();
                        let _ = (&mut reader).take(64 * 1024).read_to_end(&mut buf);
                        let txt = String::from_utf8_lossy(&buf);
                        parse_robots_disallow(&txt, &self.config.user_agent)
                    }
                    _ => Vec::new(),
                };
                self.robots_cache
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(origin, fetched_rules.clone());
                fetched_rules
            }
        };
        let path = url.path();
        if rules.iter().any(|prefix| path.starts_with(prefix)) {
            return Err(PortError::Refused(format!(
                "disallowed by robots.txt: {path}"
            )));
        }
        Ok(())
    }

    fn build_agent(&self) -> ureq::Agent {
        let cfg = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(self.config.timeout_secs)))
            .max_redirects(0)
            .http_status_as_error(false)
            .build();
        ureq::Agent::with_parts(
            cfg,
            ureq::unversioned::transport::DefaultConnector::default(),
            SafeResolver {
                allow_private: self.config.allow_private_net_for_tests,
            },
        )
    }

    fn throttle(&self, host: &str) {
        if self.config.min_delay_ms == 0 {
            return;
        }
        let delay = Duration::from_millis(self.config.min_delay_ms);
        let now = Instant::now();
        let mut guard = self.last_host_hit.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(prev) = guard.get(host).copied() {
            let elapsed = now.duration_since(prev);
            if elapsed < delay {
                std::thread::sleep(delay - elapsed);
            }
        }
        guard.insert(host.to_string(), Instant::now());
    }

    fn consume_fetch_slot(&self) -> Result<(), PortError> {
        if self.config.max_fetches == 0 {
            self.fetch_count.fetch_add(1, Ordering::Relaxed);
            return Ok(());
        }
        let mut current = self.fetch_count.load(Ordering::Relaxed);
        loop {
            if current >= self.config.max_fetches {
                return Err(PortError::Budget);
            }
            match self.fetch_count.compare_exchange_weak(
                current,
                current + 1,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return Ok(()),
                Err(next) => current = next,
            }
        }
    }

    fn fetch_impl(&self, uri: &str) -> Result<Fetched, PortError> {
        let agent = self.build_agent();
        let mut current = uri.to_string();
        let mut hops = 0usize;

        loop {
            let validated = check_url_policy(&current, self.config.allow_private_net_for_tests)?;
            self.check_robots(&agent, &validated)?;
            self.consume_fetch_slot()?;
            let host = validated
                .host_str()
                .unwrap_or_default()
                .to_ascii_lowercase();
            self.throttle(&host);

            let mut resp = agent
                .get(validated.as_str())
                .header("User-Agent", &self.config.user_agent)
                .call()
                .map_err(|e| PortError::Network(format!("request failed: {e}")))?;

            let status = resp.status().as_u16();
            if (300..400).contains(&status) {
                let location = resp
                    .headers()
                    .get("location")
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.to_string());
                let loc = location.ok_or_else(|| {
                    PortError::Network(format!("redirect {status} without location"))
                })?;
                hops += 1;
                if hops > MAX_REDIRECTS {
                    return Err(PortError::Refused("too many redirects".into()));
                }
                // Resolve relative redirects against the current URL.
                let next = validated
                    .join(&loc)
                    .map_err(|e| PortError::Refused(format!("bad redirect target: {e}")))?;
                current = next.into();
                continue;
            }
            if status >= 400 {
                return Err(PortError::Network(format!("http status {status}")));
            }

            let content_type = resp
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("text/plain")
                .to_string();
            let final_uri = validated.to_string();

            let mut buf = Vec::new();
            {
                let mut reader = resp.body_mut().as_reader();
                let mut limited = (&mut reader).take((self.config.max_bytes as u64) + 1);
                limited
                    .read_to_end(&mut buf)
                    .map_err(|e| PortError::Network(format!("read body: {e}")))?;
            }
            if buf.len() > self.config.max_bytes {
                return Err(PortError::Refused(format!(
                    "payload exceeds max_bytes ({})",
                    self.config.max_bytes
                )));
            }

            validate_text(&buf)?;
            return Ok(build_fetched(final_uri, content_type, &buf));
        }
    }
}

impl Fetch for WebFetcher {
    fn fetch(&self, uri: &str) -> Result<Fetched, PortError> {
        self.fetch_impl(uri)
    }
}

fn validate_text(bytes: &[u8]) -> Result<(), PortError> {
    if [
        b"%PDF-".as_slice(),
        b"PK\x03\x04",
        b"PK\x05\x06",
        b"\x89PNG",
        b"\xd0\xcf\x11\xe0",
        b"HWP Document File",
        b"\xff\xd8\xff",
    ]
    .iter()
    .any(|magic| bytes.starts_with(magic))
        || bytes.contains(&0)
        || std::str::from_utf8(bytes).is_err()
    {
        return Err(PortError::Refused("binary or non-UTF-8 input: extract clean UTF-8 text, then use onto add <file> --text extracted.txt".into()));
    }
    Ok(())
}

pub fn with_sidecar(
    path: &std::path::Path,
    sidecar: &std::path::Path,
    max_bytes: usize,
) -> Result<Fetched, PortError> {
    let read = |p: &std::path::Path| -> Result<Vec<u8>, PortError> {
        let mut v = Vec::new();
        std::fs::File::open(p)
            .and_then(|f| {
                f.take((max_bytes as u64).saturating_add(1))
                    .read_to_end(&mut v)
            })
            .map_err(|e| PortError::Io(e.to_string()))?;
        if v.len() > max_bytes {
            return Err(PortError::Refused("content exceeds max_bytes".into()));
        }
        Ok(v)
    };
    let bytes = read(path)?;
    let text = read(sidecar)?;
    validate_text(&text)?;
    let extracted_text =
        String::from_utf8(text).map_err(|_| PortError::BadOutput("invalid UTF-8".into()))?;
    if extracted_text.trim().is_empty() {
        return Err(PortError::Refused("empty --text file".into()));
    }
    Ok(base_fetched(
        &format!("file://{}", path.display()),
        "application/octet-stream",
        &bytes,
        extracted_text,
        "utf8-sidecar",
    ))
}

fn attr<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    let mut rest = tag;
    while let Some((left, right)) = rest.split_once('=') {
        let name = left.split_whitespace().last()?;
        let value = right.trim_start();
        let (v, next) = match value.chars().next()? {
            ch @ ('"' | '\'') => value[1..].split_once(ch)?,
            _ => value.split_once(char::is_whitespace).unwrap_or((value, "")),
        };
        if name.eq_ignore_ascii_case(key) {
            return Some(v);
        }
        rest = next;
    }
    None
}

/// Read a publication hint only from an explicit date tag, never a retrieval or edit date.
pub fn published_hint(
    bytes: &[u8],
    media_type: &str,
) -> Option<(onto_core::model::PartialDate, String)> {
    if !media_type.to_ascii_lowercase().contains("html") {
        return None;
    }
    let html = std::str::from_utf8(bytes).ok()?;
    for raw in html.split('<') {
        let Some(tag) = raw
            .split('>')
            .next()
            .filter(|s| s.get(..4).is_some_and(|x| x.eq_ignore_ascii_case("meta")))
        else {
            continue;
        };
        let Some(field) = attr(tag, "property")
            .or_else(|| attr(tag, "name"))
            .or_else(|| attr(tag, "itemprop"))
        else {
            continue;
        };
        if !matches!(
            field.to_ascii_lowercase().as_str(),
            "article:published_time"
                | "datepublished"
                | "pubdate"
                | "dc.date"
                | "date"
                | "citation_publication_date"
        ) {
            continue;
        }
        if let Some(date) = attr(tag, "content").and_then(|v| v.split(['T', ' ']).next()) {
            let date = onto_core::model::PartialDate(date.replace('/', "-"));
            if date.to_start_ts().is_some() {
                return Some((date, field.to_owned()));
            }
        }
    }
    None
}

fn build_fetched(final_uri: String, content_type: String, bytes: &[u8]) -> Fetched {
    let is_html = content_type.to_ascii_lowercase().contains("html");
    let text = if is_html {
        let raw = String::from_utf8_lossy(bytes);
        let (title, md) = extract_html_to_markdown(&raw, &final_uri);
        let mut f = base_fetched(&final_uri, &content_type, bytes, md, "dom_smoothie");
        if f.title.is_none() {
            f.title = title;
        }
        return f;
    } else {
        String::from_utf8_lossy(bytes).to_string()
    };
    let extractor = if content_type.to_ascii_lowercase().contains("text") {
        "identity"
    } else {
        "bytes-utf8"
    };
    base_fetched(&final_uri, &content_type, bytes, text, extractor)
}

fn base_fetched(
    final_uri: &str,
    content_type: &str,
    bytes: &[u8],
    extracted_text: String,
    extractor: &str,
) -> Fetched {
    Fetched {
        final_uri: final_uri.to_string(),
        media_type: content_type.to_string(),
        title: None,
        bytes: bytes.to_vec(),
        extracted_text,
        extractor: extractor.to_string(),
    }
}

// ───────────────────────── Local files ─────────────────────────

/// Read a local file from disk, capped at `max_bytes`.
pub fn read_local_file(path: &std::path::Path, max_bytes: usize) -> Result<Fetched, PortError> {
    let file = std::fs::File::open(path)
        .map_err(|e| PortError::Io(format!("open {}: {e}", path.display())))?;
    let uri = format!("file://{}", path.display());
    let title = path.file_name().map(|n| n.to_string_lossy().to_string());
    read_from_reader(file, &uri, title, max_bytes)
}

/// Read up to `max_bytes` from an arbitrary reader, returning a `Fetched`.
pub fn read_from_reader(
    reader: impl Read,
    uri: &str,
    title: Option<String>,
    max_bytes: usize,
) -> Result<Fetched, PortError> {
    let mut buf = Vec::new();
    let mut limited = reader.take((max_bytes as u64) + 1);
    limited
        .read_to_end(&mut buf)
        .map_err(|e| PortError::Io(format!("read: {e}")))?;
    if buf.len() > max_bytes {
        return Err(PortError::Refused(format!(
            "content exceeds max_bytes ({max_bytes})"
        )));
    }
    validate_text(&buf)?;
    let lower = uri.to_ascii_lowercase();
    let (media_type, text, extractor) = if lower.ends_with(".html") || lower.ends_with(".htm") {
        let raw = String::from_utf8_lossy(&buf).to_string();
        let (inline_title, md) = extract_html_to_markdown(&raw, uri);
        let mut f = base_fetched(uri, "text/html", &buf, md, "dom_smoothie");
        f.title = title.or(inline_title);
        return Ok(f);
    } else if lower.ends_with(".md") || lower.ends_with(".markdown") || lower.ends_with(".txt") {
        (
            "text/plain".to_string(),
            String::from_utf8_lossy(&buf).to_string(),
            "identity",
        )
    } else {
        let raw = String::from_utf8_lossy(&buf).to_string();
        ("application/octet-stream".to_string(), raw, "bytes-utf8")
    };
    let mut fetched = base_fetched(uri, &media_type, &buf, text, extractor);
    fetched.title = title;
    Ok(fetched)
}

// ───────────────────────── Wikipedia search ─────────────────────────

/// MediaWiki search provider over a fixed base URL (default `https://<lang>.wikipedia.org/w/api.php`).
pub struct WikipediaSearch {
    pub config: IngestConfig,
    pub base_url_override: Option<String>,
}

impl WikipediaSearch {
    pub fn new(config: IngestConfig) -> Self {
        Self {
            config,
            base_url_override: None,
        }
    }

    pub fn with_base_url(config: IngestConfig, base_url: String) -> Self {
        Self {
            config,
            base_url_override: Some(base_url),
        }
    }

    fn normalize_lang(lang: &str) -> String {
        let candidate = lang.trim().to_ascii_lowercase();
        let valid = candidate.len() >= 2
            && candidate.len() <= 5
            && candidate.chars().all(|c| c.is_ascii_lowercase());
        if valid { candidate } else { "en".to_string() }
    }

    fn endpoint(&self, lang: &str) -> String {
        if let Some(base) = &self.base_url_override {
            return base.clone();
        }
        format!("https://{lang}.wikipedia.org/w/api.php")
    }
}

#[derive(serde::Deserialize)]
struct MwSearchResponse {
    #[serde(default)]
    query: Option<MwQuery>,
}

#[derive(serde::Deserialize)]
struct MwQuery {
    #[serde(default)]
    search: Vec<MwSearchHit>,
}

#[derive(serde::Deserialize)]
struct MwSearchHit {
    #[serde(default)]
    title: String,
    #[serde(default)]
    snippet: String,
    #[serde(default)]
    pageid: Option<i64>,
}

impl Search for WikipediaSearch {
    fn name(&self) -> &str {
        "wikipedia"
    }

    fn search(&self, query: &str, lang: &str, limit: u8) -> Result<Vec<SearchHit>, PortError> {
        let normalized_lang = Self::normalize_lang(lang);
        let endpoint = self.endpoint(&normalized_lang);
        let limit = limit.clamp(1, 50);

        let agent_cfg = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(self.config.timeout_secs)))
            .max_redirects(2)
            .http_status_as_error(false)
            .build();
        let agent = ureq::Agent::new_with_config(agent_cfg);

        let mut resp = agent
            .get(&endpoint)
            .query("action", "query")
            .query("list", "search")
            .query("srsearch", query)
            .query("srlimit", limit.to_string())
            .query("format", "json")
            .query("utf8", "1")
            .header("User-Agent", &self.config.user_agent)
            .call()
            .map_err(|e| PortError::Network(format!("search request failed: {e}")))?;

        let status = resp.status().as_u16();
        if status >= 400 {
            return Err(PortError::Network(format!("search http status {status}")));
        }

        let mut buf = Vec::new();
        {
            let mut reader = resp.body_mut().as_reader();
            let mut limited = (&mut reader).take((self.config.max_bytes as u64) + 1);
            limited
                .read_to_end(&mut buf)
                .map_err(|e| PortError::Network(format!("read search body: {e}")))?;
        }
        if buf.len() > self.config.max_bytes {
            return Err(PortError::Refused(
                "search payload exceeds max_bytes".into(),
            ));
        }

        let parsed: MwSearchResponse = serde_json::from_slice(&buf)
            .map_err(|e| PortError::BadOutput(format!("search json: {e}")))?;

        let mut hits = Vec::new();
        if let Some(q) = parsed.query {
            for h in q.search.into_iter().take(limit as usize) {
                let snippet = strip_inline_tags(&h.snippet);
                let uri = match h.pageid {
                    Some(id) => format!("https://{normalized_lang}.wikipedia.org/?curid={id}"),
                    None => format!(
                        "https://{normalized_lang}.wikipedia.org/wiki/{}",
                        h.title.replace(' ', "_")
                    ),
                };
                hits.push(SearchHit {
                    uri,
                    title: h.title,
                    snippet,
                });
            }
        }
        Ok(hits)
    }
}

// ───────────────────────── Tests ─────────────────────────

#[cfg(test)]
mod v1_tests {
    use super::*;
    #[test]
    fn reject_binary_before_lossy_decode() {
        for bytes in [
            b"%PDF-1.5".as_slice(),
            b"PK\x03\x04",
            b"\x89PNG",
            b"\xd0\xcf\x11\xe0",
            b"a\0b",
        ] {
            assert!(
                read_from_reader(bytes, "test", None, 500)
                    .unwrap_err()
                    .to_string()
                    .contains("--text")
            );
        }
    }
    #[test]
    fn date_meta_works_in_any_order() {
        let html = br#"<META content="1889-02-01T12:40:00" property="article:published_time">"#;
        assert_eq!(published_hint(html, "text/html").unwrap().0.0, "1889-02-01");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpListener;
    use std::thread;

    fn spawn_server(response: Vec<u8>) -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let handle = thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 4096];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(&response);
                let _ = stream.flush();
            }
        });
        (format!("http://{addr}"), handle)
    }

    fn http_response(status: u16, reason: &str, headers: &[(&str, &str)], body: &str) -> Vec<u8> {
        let mut s = format!("HTTP/1.1 {status} {reason}\r\n");
        s.push_str(&format!("Content-Length: {}\r\n", body.len()));
        for (k, v) in headers {
            s.push_str(&format!("{k}: {v}\r\n"));
        }
        s.push_str("\r\n");
        s.push_str(body);
        s.into_bytes()
    }

    #[test]
    fn rejects_file_and_bad_schemes() {
        assert!(check_url_policy("file:///etc/passwd", true).is_err());
        assert!(check_url_policy("ftp://example.com/x", true).is_err());
        assert!(check_url_policy("gopher://example.com/x", true).is_err());
    }

    #[test]
    fn rejects_localhost_and_loopback() {
        assert!(check_url_policy("http://localhost/x", false).is_err());
        assert!(check_url_policy("http://127.0.0.1/x", false).is_err());
        assert!(check_url_policy("http://169.254.169.254/latest", false).is_err());
        assert!(check_url_policy("http://10.0.0.5/x", false).is_err());
        assert!(check_url_policy("http://192.168.1.5/x", false).is_err());
    }

    #[test]
    fn allows_loopback_when_permitted() {
        assert!(check_url_policy("http://127.0.0.1:8080/x", true).is_ok());
        assert!(check_url_policy("http://localhost:8080/x", true).is_ok());
    }

    #[test]
    fn private_shorthand_hosts_rejected() {
        assert!(check_url_policy("http://myhost.local/x", false).is_err());
        assert!(check_url_policy("http://intranet.internal/x", false).is_err());
    }

    #[test]
    fn local_file_reading_and_cap() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("onto_ingest_test_{}.txt", std::process::id()));
        std::fs::write(&path, "hello world").expect("write");
        let fetched = read_local_file(&path, 1024).expect("read");
        assert_eq!(fetched.extracted_text, "hello world");
        let err = read_local_file(&path, 3);
        assert!(err.is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn strip_tags_fallback_removes_scripts_and_nav() {
        let html = "<html><head><script>var x=1;</script><style>body{}</style></head>\
            <body><nav>MENU</nav><article><p>Article body paragraph with enough content here.</p></article>\
            <footer>FOOTER</footer></body></html>";
        let (_title, md) = extract_html_to_markdown(html, "https://example.com/a");
        assert!(md.contains("Article body paragraph"));
        assert!(!md.contains("var x=1"));
        assert!(!md.contains("body{}"));
    }

    #[test]
    fn fetches_simple_body_and_enforces_cap() {
        let body = "abcdefghij";
        let server_resp = http_response(200, "OK", &[("Content-Type", "text/plain")], body);
        let (base, handle) = spawn_server(server_resp);
        let cfg = IngestConfig {
            allow_private_net_for_tests: true,
            min_delay_ms: 0,
            ..Default::default()
        };
        let fetcher = WebFetcher::new(cfg);
        let fetched = fetcher.fetch(&format!("{base}/x")).expect("fetch");
        assert_eq!(fetched.extracted_text, body);
        handle.join().expect("join");

        let server_resp2 = http_response(200, "OK", &[("Content-Type", "text/plain")], body);
        let (base2, handle2) = spawn_server(server_resp2);
        let cfg2 = IngestConfig {
            allow_private_net_for_tests: true,
            min_delay_ms: 0,
            max_bytes: 3,
            ..Default::default()
        };
        let fetcher2 = WebFetcher::new(cfg2);
        let err = fetcher2.fetch(&format!("{base2}/x"));
        assert!(err.is_err());
        handle2.join().expect("join");
    }

    #[test]
    fn follows_redirect() {
        // First server redirects to a second server.
        let body = "final destination text";
        let server_resp_final = http_response(200, "OK", &[("Content-Type", "text/plain")], body);
        let (base_final, handle_final) = spawn_server(server_resp_final);

        let mut small_final = base_final.clone();
        small_final.push_str("/final");
        let loc = small_final.replace("http://", "");
        let _ = loc;

        let server_resp_redirect = http_response(
            302,
            "Found",
            &[("Location", &format!("{base_final}/final"))],
            "",
        );
        let (base_redir, handle_redir) = spawn_server(server_resp_redirect);

        let cfg = IngestConfig {
            allow_private_net_for_tests: true,
            min_delay_ms: 0,
            ..Default::default()
        };
        let fetcher = WebFetcher::new(cfg);
        let fetched = fetcher
            .fetch(&format!("{base_redir}/start"))
            .expect("redirect fetch");
        assert_eq!(fetched.extracted_text, body);
        handle_redir.join().expect("join redir");
        handle_final.join().expect("join final");
    }

    #[test]
    fn blocks_redirect_to_forbidden_scheme() {
        let server_resp = http_response(302, "Found", &[("Location", "file:///etc/passwd")], "");
        let (base, handle) = spawn_server(server_resp);
        let cfg = IngestConfig {
            allow_private_net_for_tests: true,
            min_delay_ms: 0,
            ..Default::default()
        };
        let fetcher = WebFetcher::new(cfg);
        let err = fetcher.fetch(&format!("{base}/start"));
        assert!(err.is_err());
        handle.join().expect("join");
    }

    #[test]
    fn wikipedia_search_parses_json() {
        let body = r#"{"query":{"search":[
            {"pageid":123,"title":"Rust (programming language)","snippet":"<span class=\"searchmatch\">Rust</span> is a language"}
        ]}}"#;
        let server_resp = http_response(200, "OK", &[("Content-Type", "application/json")], body);
        let (base, handle) = spawn_server(server_resp);

        let cfg = IngestConfig {
            allow_private_net_for_tests: true,
            min_delay_ms: 0,
            ..Default::default()
        };
        let search = WikipediaSearch::with_base_url(cfg, format!("{base}/w/api.php"));
        let hits = search.search("rust", "en", 5).expect("search");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Rust (programming language)");
        assert!(hits[0].snippet.contains("Rust is a language"));
        assert!(!hits[0].snippet.contains("<span"));
        handle.join().expect("join");
    }

    #[test]
    fn lang_normalization_fallback() {
        assert_eq!(WikipediaSearch::normalize_lang("en"), "en");
        assert_eq!(WikipediaSearch::normalize_lang("EN"), "en");
        assert_eq!(WikipediaSearch::normalize_lang("zh-yue"), "en");
        assert_eq!(WikipediaSearch::normalize_lang("x"), "en");
    }

    #[test]
    fn robots_parser_and_fetch_cap() {
        let rules = parse_robots_disallow(
            "User-agent: *\nDisallow: /private/\nDisallow: /admin\n\nUser-agent: otherbot\nDisallow: /other\n",
            "open-onto/0.1",
        );
        assert_eq!(rules, vec!["/private/".to_string(), "/admin".to_string()]);

        let cfg = IngestConfig {
            allow_private_net_for_tests: true,
            min_delay_ms: 0,
            max_fetches: 1,
            ..Default::default()
        };
        let server_resp = http_response(200, "OK", &[("Content-Type", "text/plain")], "ok");
        let (base, handle) = spawn_server(server_resp);
        let fetcher = WebFetcher::new(cfg);
        assert!(fetcher.fetch(&format!("{base}/first")).is_ok());
        assert!(matches!(
            fetcher.fetch(&format!("{base}/second")),
            Err(PortError::Budget)
        ));
        handle.join().expect("join");
    }

    #[test]
    fn ipv6_compat_and_nat64_embedded_loopback_blocked() {
        assert!(check_url_policy("http://[::127.0.0.1]/", false).is_err());
        assert!(check_url_policy("http://[64:ff9b::7f00:1]/", false).is_err());
        assert!(check_url_policy("http://[::ffff:0:127.0.0.1]/", false).is_err());
    }
}
