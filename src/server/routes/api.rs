/// /api/v1/* routes — Leptos server functions are registered separately via
/// `leptos_axum::route_handlers`. This module is the place to add explicit
/// Axum handlers for REST endpoints that live beside server functions.
///
/// Mount point: /api/v1
///
/// Example:
///   .route("/users/:id", get(get_user_handler))

#[cfg(feature = "ssr")]
use axum::Router;

use crate::server::state::AppState;

#[cfg(feature = "ssr")]
pub fn api_router() -> Router<AppState> {
    Router::<AppState>::new()
    // .route("/v1/users/:id", get(handlers::get_user))
}
