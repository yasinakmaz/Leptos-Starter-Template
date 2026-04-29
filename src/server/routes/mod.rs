#[cfg(feature = "ssr")]
pub mod api;
#[cfg(feature = "ssr")]
pub mod auth;
#[cfg(feature = "ssr")]
pub mod static_assets;

#[cfg(feature = "ssr")]
pub use api::api_router;
#[cfg(feature = "ssr")]
pub use auth::auth_router;
#[cfg(feature = "ssr")]
pub use static_assets::build_static_service;
