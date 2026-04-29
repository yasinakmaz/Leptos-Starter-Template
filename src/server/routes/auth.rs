#[cfg(feature = "ssr")]
use axum::Router;
#[cfg(feature = "ssr")]
use tower_governor::GovernorLayer;

use crate::server::state::AppState;

/// Auth routes — mounted at /auth. Carries its own strict rate-limit layer.
#[cfg(feature = "ssr")]
pub fn auth_router(
    auth_governor: std::sync::Arc<
        tower_governor::governor::GovernorConfig<
            tower_governor::key_extractor::SmartIpKeyExtractor,
            governor::middleware::StateInformationMiddleware,
        >,
    >,
) -> Router<AppState> {
    Router::<AppState>::new()
        // Add auth-specific handlers here:
        // .route("/login",  post(handlers::login))
        // .route("/logout", post(handlers::logout))
        .layer(GovernorLayer::new(auth_governor))
}
