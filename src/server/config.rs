#[cfg(feature = "ssr")]
use std::env;

#[cfg(feature = "ssr")]
#[derive(Clone, Debug)]
pub struct AppConfig {
    pub environment: AppEnvironment,
    pub allowed_origins: Vec<String>,
    pub cors_allow_credentials: bool,
    pub max_body_bytes: usize,
    pub request_timeout_secs: u64,
    pub api_rate_per_second: u64,
    pub api_rate_burst: u32,
    pub auth_rate_per_second: u64,
    pub auth_rate_burst: u32,
}

#[cfg(feature = "ssr")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppEnvironment {
    Development,
    Production,
}

#[cfg(feature = "ssr")]
impl AppConfig {
    pub fn from_env() -> Self {
        let environment = match env::var("APP_ENV")
            .unwrap_or_else(|_| "development".to_string())
            .to_ascii_lowercase()
            .as_str()
        {
            "prod" | "production" => AppEnvironment::Production,
            _ => AppEnvironment::Development,
        };

        Self {
            environment,
            allowed_origins: env_list("APP_ALLOWED_ORIGINS"),
            cors_allow_credentials: env_bool("APP_CORS_ALLOW_CREDENTIALS", false),
            max_body_bytes: env_usize("APP_MAX_BODY_BYTES", 2 * 1024 * 1024),
            request_timeout_secs: env_u64("APP_REQUEST_TIMEOUT_SECS", 30),
            api_rate_per_second: env_u64("APP_API_RATE_PER_SECOND", 1),
            api_rate_burst: env_u32("APP_API_RATE_BURST", 120),
            auth_rate_per_second: env_u64("APP_AUTH_RATE_PER_SECOND", 4),
            auth_rate_burst: env_u32("APP_AUTH_RATE_BURST", 5),
        }
    }

    pub fn is_production(&self) -> bool {
        self.environment == AppEnvironment::Production
    }
}

#[cfg(feature = "ssr")]
fn env_list(key: &str) -> Vec<String> {
    env::var(key)
        .ok()
        .map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(feature = "ssr")]
fn env_bool(key: &str, default: bool) -> bool {
    env::var(key)
        .ok()
        .and_then(|value| value.parse::<bool>().ok())
        .unwrap_or(default)
}

#[cfg(feature = "ssr")]
fn env_u64(key: &str, default: u64) -> u64 {
    env::var(key)
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

#[cfg(feature = "ssr")]
fn env_u32(key: &str, default: u32) -> u32 {
    env::var(key)
        .ok()
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

#[cfg(feature = "ssr")]
fn env_usize(key: &str, default: usize) -> usize {
    env::var(key)
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}
