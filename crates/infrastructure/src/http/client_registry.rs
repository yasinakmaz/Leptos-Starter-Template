use super::{auth_client::AuthApiClient, config::HttpClientConfig};

/// Holds all named HTTP clients. Add a new field here for each external API.
///
/// Configuration is loaded from environment variables per-client.
/// Pattern: `{PREFIX}_BASE_URL`, `{PREFIX}_TIMEOUT_SECS`, `{PREFIX}_MAX_RETRIES`, `{PREFIX}_BEARER_TOKEN`
///
/// Env prefixes:
///   - Auth API   → `AUTH_API_*`
///   - Payment API → `PAYMENT_API_*`  (add when needed)
#[derive(Clone)]
pub struct ApiClientRegistry {
    pub auth: AuthApiClient,
    // pub payment: PaymentApiClient,  ← add new clients here
}

impl ApiClientRegistry {
    pub fn from_env() -> Self {
        Self {
            auth: AuthApiClient::new(&HttpClientConfig::from_env("AUTH_API")),
        }
    }
}
