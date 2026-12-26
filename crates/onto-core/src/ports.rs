//! Synchronous port traits implemented by `onto-ingest` and `onto-llm`.

#[derive(Debug, Clone, thiserror::Error)]
pub enum PortError {
    #[error("network: {0}")]
    Network(String),
    #[error("refused by policy: {0}")]
    Refused(String),
    #[error("budget cap reached")]
    Budget,
    #[error("provider returned unusable output: {0}")]
    BadOutput(String),
    #[error("not configured: {0}")]
    NotConfigured(String),
    #[error("io: {0}")]
    Io(String),
}

pub struct LlmRequest<'a> {
    /// Byte-identical static system prefix across calls for KV cache hits.
    pub system: &'a str,
    pub user: &'a str,
    pub max_output_tokens: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlmReply {
    pub text: String,
    pub truncated: bool,
    pub input_hit_tokens: u32,
    pub input_miss_tokens: u32,
    pub output_tokens: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LlmUsage {
    pub reasoning_tokens: u32,
    pub finish_reason: String,
    pub cost_micro_usd: u64,
}

pub trait Llm: Send + Sync {
    fn model_id(&self) -> &str;
    fn complete(&self, req: &LlmRequest<'_>) -> Result<LlmReply, PortError>;
    fn complete_ex(&self, req: &LlmRequest<'_>) -> Result<(LlmReply, LlmUsage), PortError> {
        self.complete(req).map(|r| (r, LlmUsage::default()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    pub final_uri: String,
    pub media_type: String,
    pub title: Option<String>,
    pub bytes: Vec<u8>,
    pub extracted_text: String,
    pub extractor: String,
}

pub trait Fetch: Send + Sync {
    fn fetch(&self, uri: &str) -> Result<Fetched, PortError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub uri: String,
    pub title: String,
    pub snippet: String,
}

pub trait Search: Send + Sync {
    fn name(&self) -> &str;
    fn search(&self, query: &str, lang: &str, limit: u8) -> Result<Vec<SearchHit>, PortError>;
}
