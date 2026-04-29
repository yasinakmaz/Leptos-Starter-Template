use std::env;
use std::time::Duration;

/// Per-client configuration loaded from environment variables.
#[derive(Debug, Clone)]
pub struct HttpClientConfig {
    pub base_url: String,
    pub timeout: Duration,
    pub max_retries: u32,
    pub bearer_token: Option<String>,
}

impl HttpClientConfig {
    /// Load a named client config from env vars.
    ///
    /// Env prefix pattern: `{PREFIX}_BASE_URL`, `{PREFIX}_TIMEOUT_SECS`, etc.
    /// Example: `AUTH_API_BASE_URL`, `AUTH_API_TIMEOUT_SECS`
    pub fn from_env(prefix: &str) -> Self {
        let base_url = env::var(format!("{prefix}_BASE_URL"))
            .unwrap_or_else(|_| "http://localhost:8080".to_string());

        let timeout_secs = env::var(format!("{prefix}_TIMEOUT_SECS"))
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(30);

        let max_retries = env::var(format!("{prefix}_MAX_RETRIES"))
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(3);

        let bearer_token = env::var(format!("{prefix}_BEARER_TOKEN")).ok();

        Self {
            base_url,
            timeout: Duration::from_secs(timeout_secs),
            max_retries,
            bearer_token,
        }
    }
}
