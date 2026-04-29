use super::config::HttpClientConfig;
use application::errors::AppError;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
use reqwest_middleware::{ClientBuilder, ClientWithMiddleware};
use reqwest_retry::{RetryTransientMiddleware, policies::ExponentialBackoff};
use serde::{Serialize, de::DeserializeOwned};

/// Shared HTTP base — a raw reqwest::Client for building requests, plus a
/// ClientWithMiddleware for executing them (retry, etc.).
#[derive(Clone)]
pub struct BaseHttpClient {
    /// Used only for building typed request objects (json, headers, etc.)
    builder: reqwest::Client,
    /// Executes requests through the middleware chain.
    executor: ClientWithMiddleware,
    pub base_url: String,
}

impl BaseHttpClient {
    pub fn new(config: &HttpClientConfig) -> Self {
        let retry_policy =
            ExponentialBackoff::builder().build_with_max_retries(config.max_retries);

        let mut default_headers = HeaderMap::new();
        if let Some(token) = &config.bearer_token {
            if let Ok(value) = HeaderValue::from_str(&format!("Bearer {token}")) {
                default_headers.insert(AUTHORIZATION, value);
            }
        }

        let raw = reqwest::Client::builder()
            .timeout(config.timeout)
            .default_headers(default_headers.clone())
            .build()
            .expect("failed to build reqwest client");

        // Build a second identical client for the middleware executor
        let raw_for_middleware = reqwest::Client::builder()
            .timeout(config.timeout)
            .default_headers(default_headers)
            .build()
            .expect("failed to build reqwest client");

        let executor = ClientBuilder::new(raw_for_middleware)
            .with(RetryTransientMiddleware::new_with_policy(retry_policy))
            .build();

        Self {
            builder: raw,
            executor,
            base_url: config.base_url.trim_end_matches('/').to_string(),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{}", self.base_url, path.trim_start_matches('/'))
    }

    pub async fn get<R>(&self, path: &str) -> Result<R, AppError>
    where
        R: DeserializeOwned,
    {
        let request = self
            .builder
            .get(self.url(path))
            .build()
            .map_err(|e| AppError::Gateway(e.to_string()))?;

        let resp = self
            .executor
            .execute(request)
            .await
            .map_err(|e| AppError::Gateway(e.to_string()))?;

        resp.json::<R>()
            .await
            .map_err(|e| AppError::Gateway(e.to_string()))
    }

    pub async fn post<B, R>(&self, path: &str, body: &B) -> Result<R, AppError>
    where
        B: Serialize + Send + Sync,
        R: DeserializeOwned,
    {
        let request = self
            .builder
            .post(self.url(path))
            .json(body)
            .build()
            .map_err(|e| AppError::Gateway(e.to_string()))?;

        let resp = self
            .executor
            .execute(request)
            .await
            .map_err(|e| AppError::Gateway(e.to_string()))?;

        resp.json::<R>()
            .await
            .map_err(|e| AppError::Gateway(e.to_string()))
    }
}
