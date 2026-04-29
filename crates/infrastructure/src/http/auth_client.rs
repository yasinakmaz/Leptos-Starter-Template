use super::{base::BaseHttpClient, config::HttpClientConfig};
use application::{errors::AppError, ports::AuthPort};
use domain::entities::User;
use serde::{Deserialize, Serialize};

/// Concrete implementation of `AuthPort` that talks to an external auth REST API.
#[derive(Clone)]
pub struct AuthApiClient {
    http: BaseHttpClient,
}

impl AuthApiClient {
    pub fn new(config: &HttpClientConfig) -> Self {
        Self {
            http: BaseHttpClient::new(config),
        }
    }
}

#[derive(Serialize)]
struct LoginRequest<'a> {
    email: &'a str,
    password: &'a str,
}

#[derive(Deserialize)]
struct LoginResponse {
    id: String,
    email: String,
    display_name: String,
}

impl AuthPort for AuthApiClient {
    async fn login(&self, email: &str, password: &str) -> Result<User, AppError> {
        let resp: LoginResponse = self
            .http
            .post("/v1/auth/login", &LoginRequest { email, password })
            .await?;

        Ok(User {
            id: domain::value_objects::UserId::new(resp.id),
            email: domain::value_objects::Email::new(resp.email)
                .map_err(|e| AppError::Domain(e))?,
            display_name: resp.display_name,
        })
    }

    async fn logout(&self, token: &str) -> Result<(), AppError> {
        #[derive(Serialize)]
        struct LogoutRequest<'a> {
            token: &'a str,
        }
        #[derive(Deserialize)]
        struct LogoutResponse {}

        self.http
            .post::<_, LogoutResponse>("/v1/auth/logout", &LogoutRequest { token })
            .await?;

        Ok(())
    }
}
