use crate::errors::AppError;
use domain::entities::User;
use std::future::Future;

/// Auth service trait. Infrastructure crate adapts an external auth API to this contract.
pub trait AuthPort: Send + Sync {
    fn login(
        &self,
        email: &str,
        password: &str,
    ) -> impl Future<Output = Result<User, AppError>> + Send;

    fn logout(&self, token: &str) -> impl Future<Output = Result<(), AppError>> + Send;
}
