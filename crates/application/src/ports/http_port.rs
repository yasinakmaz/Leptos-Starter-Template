use crate::errors::AppError;
use serde::{Serialize, de::DeserializeOwned};
use std::future::Future;

/// Generic HTTP gateway trait. Infrastructure crate implements this for each named client.
pub trait HttpPort: Send + Sync {
    fn get<R>(&self, path: &str) -> impl Future<Output = Result<R, AppError>> + Send
    where
        R: DeserializeOwned;

    fn post<B, R>(
        &self,
        path: &str,
        body: &B,
    ) -> impl Future<Output = Result<R, AppError>> + Send
    where
        B: Serialize + Send + Sync,
        R: DeserializeOwned;
}
