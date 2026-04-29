#[cfg(feature = "ssr")]
use axum::extract::FromRef;
use leptos::config::LeptosOptions;
#[cfg(feature = "ssr")]
use std::sync::Arc;

#[cfg(feature = "ssr")]
use infrastructure::ApiClientRegistry;

#[derive(Clone)]
pub struct AppState {
    pub leptos_options: LeptosOptions,
    #[cfg(feature = "ssr")]
    pub api_clients: Arc<ApiClientRegistry>,
}

#[cfg(feature = "ssr")]
impl FromRef<AppState> for LeptosOptions {
    fn from_ref(state: &AppState) -> Self {
        state.leptos_options.clone()
    }
}
