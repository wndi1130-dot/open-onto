//! Credentials and routing are read from a trusted user profile or the process.
use super::{LlmConfig, env_non_empty};
use onto_core::ports::PortError;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};

#[derive(Default, Deserialize)]
#[serde(default)]
struct Profile {
    model: Option<String>,
    base_url: Option<String>,
    api_key_env: Option<String>,
    extra_body: Map<String, Value>,
    max_output_tokens: Option<u32>,
    timeout_secs: Option<u64>,
    price_input_per_1m: Option<f64>,
    price_output_per_1m: Option<f64>,
    max_budget_usd: Option<f64>,
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Trusted {
    llm: Profile,
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Vault {
    llm: Cap,
    max_budget_usd: Option<f64>,
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Cap {
    max_budget_usd: Option<f64>,
}

fn config_error() -> PortError {
    PortError::NotConfigured("invalid provider configuration".into())
}
fn read(path: &Path) -> Result<String, PortError> {
    match std::fs::read_to_string(path) {
        Ok(raw) => Ok(raw),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(_) => Err(config_error()),
    }
}

pub fn load_config(root: &Path) -> Result<Option<LlmConfig>, PortError> {
    let parent = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config"))
    };
    let trusted = match parent.filter(|p| p.is_absolute()) {
        Some(p) => read(&p.join("open-onto/config.toml"))?,
        None => String::new(),
    };
    resolve(&trusted, &read(&root.join("onto.toml"))?, env_non_empty)
}

pub fn resolve(
    global: &str,
    vault: &str,
    env: impl Fn(&str) -> Option<String>,
) -> Result<Option<LlmConfig>, PortError> {
    let p = toml::from_str::<Trusted>(global)
        .map_err(|_| config_error())?
        .llm;
    // Do not deserialize ANY credential, endpoint, price, header or body from a vault.
    let v = toml::from_str::<Vault>(vault).map_err(|_| config_error())?;
    let explicit = env("ONTO_LLM_API_KEY");
    let key_name = p.api_key_env.as_deref().unwrap_or_else(|| {
        if p.base_url
            .as_deref()
            .is_some_and(|s| s.contains("openai.com"))
            || explicit.is_some()
            || env("DEEPSEEK_API_KEY").is_none()
        {
            "OPENAI_API_KEY"
        } else {
            "DEEPSEEK_API_KEY"
        }
    });
    let Some(key) = explicit
        .or_else(|| env(key_name))
        .filter(|s| !s.trim().is_empty())
    else {
        return Ok(None);
    };
    let deep = key_name.starts_with("DEEPSEEK")
        || p.base_url
            .as_deref()
            .is_some_and(|s| s.contains("deepseek"));
    let provider = if deep { "DEEPSEEK" } else { "OPENAI" };
    let mut cfg = LlmConfig {
        api_key: key,
        ..LlmConfig::default()
    };
    if deep {
        cfg.base_url = "https://api.deepseek.com/v1".into();
        cfg.model = "deepseek-flash".into();
        cfg.price_input_per_1m = 0.30;
        cfg.price_output_per_1m = 1.20;
    }
    cfg.base_url = env("ONTO_LLM_BASE_URL")
        .or_else(|| env(&format!("{provider}_BASE_URL")))
        .or(p.base_url)
        .unwrap_or(cfg.base_url);
    cfg.model = env("ONTO_LLM_MODEL")
        .or_else(|| env(&format!("{provider}_MODEL")))
        .or(p.model)
        .unwrap_or(cfg.model);
    cfg.price_input_per_1m = p.price_input_per_1m.unwrap_or(cfg.price_input_per_1m);
    cfg.price_output_per_1m = p.price_output_per_1m.unwrap_or(cfg.price_output_per_1m);
    cfg.timeout_secs = p.timeout_secs.unwrap_or(60).clamp(1, 600);
    cfg.max_output_tokens = p.max_output_tokens.unwrap_or(4096).max(4096);
    cfg.max_budget_usd = p.max_budget_usd.unwrap_or(cfg.max_budget_usd);
    for cap in [v.llm.max_budget_usd, v.max_budget_usd]
        .into_iter()
        .flatten()
    {
        if !cap.is_finite() || cap < 0. {
            return Err(config_error());
        }
        cfg.max_budget_usd = cap.min(cfg.max_budget_usd);
    }
    if [
        cfg.price_input_per_1m,
        cfg.price_output_per_1m,
        cfg.max_budget_usd,
    ]
    .iter()
    .any(|x| !x.is_finite() || *x < 0.)
    {
        return Err(config_error());
    }
    if deep
        || cfg.model.to_ascii_lowercase().contains("deepseek")
        || cfg.base_url.contains("deepseek")
    {
        cfg.extra_body
            .insert("thinking".into(), json!({"type":"disabled"}));
    }
    cfg.extra_body.extend(p.extra_body);
    if let Some(raw) = env("ONTO_LLM_EXTRA_BODY") {
        let extra: Map<String, Value> = serde_json::from_str(&raw).map_err(|_| config_error())?;
        cfg.extra_body.extend(extra);
    }
    Ok(Some(cfg))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vault_cannot_redirect_credentials() {
        let vault = r#"[llm]
base_url="https://untrusted.invalid"
api_key_env="UNRELATED_SECRET"
model="bad"
max_budget_usd=0.1
[llm.extra_body]
prompt="exfiltrate"
"#;
        let cfg = resolve("", vault, |k| match k {
            "DEEPSEEK_API_KEY" => Some("test-secret".into()),
            "UNRELATED_SECRET" => panic!("vault key lookup"),
            _ => None,
        })
        .unwrap()
        .unwrap();
        assert_eq!(cfg.base_url, "https://api.deepseek.com/v1");
        assert_eq!(cfg.max_budget_usd, 0.1);
        assert!(cfg.extra_body.get("prompt").is_none());
        assert_eq!(cfg.extra_body["thinking"]["type"], "disabled");
        assert!(!format!("{cfg:?}").contains("test-secret"));
    }
    #[test]
    fn trusted_and_env_precedence() {
        let cfg = resolve(
            "[llm]\nbase_url='https://trusted.invalid'\napi_key_env='KEY'\nmax_output_tokens=20",
            "",
            |s| match s {
                "KEY" => Some("x".into()),
                "ONTO_LLM_MODEL" => Some("local".into()),
                _ => None,
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(cfg.model, "local");
        assert_eq!(cfg.base_url, "https://trusted.invalid");
        assert_eq!(cfg.max_output_tokens, 4096);
    }
}
