#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::{Router, extract::DefaultBodyLimit, middleware};
    use leptos::config::get_configuration;
    use leptos_axum::{LeptosRoutes, generate_route_list};
    use leptos_ui_project::app::App;
    use leptos_ui_project::server::{
        config::AppConfig,
        middleware::{cache_control_middleware, security_headers_middleware, wasm_content_type_middleware},
        routes::{api_router, auth_router, build_static_service},
        state::AppState,
    };
    use std::{net::SocketAddr, sync::Arc, time::Duration};
    use tower::ServiceBuilder;
    use tower_governor::GovernorLayer;
    use tower_http::{
        catch_panic::CatchPanicLayer,
        compression::CompressionLayer,
        request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
        set_header::SetResponseHeaderLayer,
        timeout::TimeoutLayer,
        trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer},
    };

    // ── 1. Load .env (dev only, silently ignored in prod) ─────────────────────
    let _ = dotenvy::dotenv();

    // ── 2. Config & tracing ───────────────────────────────────────────────────
    let app_config = AppConfig::from_env();
    init_tracing(&app_config);

    // ── 3. Leptos options ─────────────────────────────────────────────────────
    let conf = get_configuration(None).unwrap();
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;
    let routes = generate_route_list(App);

    // ── 4. Infrastructure: HTTP clients ───────────────────────────────────────
    let api_clients = Arc::new(infrastructure::ApiClientRegistry::from_env());

    // ── 5. App state ──────────────────────────────────────────────────────────
    let state = AppState {
        leptos_options: leptos_options.clone(),
        api_clients,
    };

    // ── 6. Rate limit configs ─────────────────────────────────────────────────
    let api_governor_conf  = governor_config(app_config.api_rate_per_second,  app_config.api_rate_burst);
    let auth_governor_conf = governor_config(app_config.auth_rate_per_second, app_config.auth_rate_burst);

    // ── 7. Router ─────────────────────────────────────────────────────────────
    let pkg_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/site/pkg");
    let static_assets = ServiceBuilder::new()
        .layer(SetResponseHeaderLayer::overriding(
            axum::http::header::CACHE_CONTROL,
            axum::http::HeaderValue::from_static("public, max-age=31536000, immutable"),
        ))
        .service(build_static_service(pkg_dir));

    let app = Router::new()
        .nest_service("/pkg", static_assets)
        .nest("/auth",             auth_router(auth_governor_conf))
        .nest("/api",              api_router())
        .leptos_routes(&state, routes, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler::<AppState, _>(shell))
        .layer(middleware::from_fn(wasm_content_type_middleware))
        .layer(middleware::from_fn(cache_control_middleware))
        .layer(middleware::from_fn(security_headers_middleware))
        .layer(
            ServiceBuilder::new()
                .layer(DefaultBodyLimit::max(app_config.max_body_bytes))
                .layer(CatchPanicLayer::new())
                .layer(CompressionLayer::new())
                .layer(PropagateRequestIdLayer::x_request_id())
                .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
                .layer(
                    TraceLayer::new_for_http()
                        .make_span_with(DefaultMakeSpan::new().include_headers(true))
                        .on_response(DefaultOnResponse::new().level(tracing::Level::INFO)),
                )
                .layer(cors_layer(&app_config))
                .layer(GovernorLayer::new(api_governor_conf))
                .layer(TimeoutLayer::with_status_code(
                    axum::http::StatusCode::REQUEST_TIMEOUT,
                    Duration::from_secs(app_config.request_timeout_secs),
                )),
        )
        .with_state(state);

    // ── 8. Serve ──────────────────────────────────────────────────────────────
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!(%addr, environment = ?app_config.environment, "listening");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .unwrap();
}

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(feature = "ssr")]
fn init_tracing(config: &leptos_ui_project::server::config::AppConfig) {
    use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,tower_http=info,leptos_ui_project=debug"));

    if config.is_production() {
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer().json())
            .init();
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer().pretty())
            .init();
    }
}

#[cfg(feature = "ssr")]
fn cors_layer(config: &leptos_ui_project::server::config::AppConfig) -> tower_http::cors::CorsLayer {
    use axum::http::{HeaderValue, Method, header};
    use tower_http::cors::{AllowOrigin, Any, CorsLayer};

    let mut layer = CorsLayer::new()
        .allow_methods([
            Method::GET, Method::POST, Method::PUT,
            Method::PATCH, Method::DELETE, Method::OPTIONS,
        ])
        .allow_headers([
            header::ACCEPT, header::AUTHORIZATION, header::CONTENT_TYPE,
            header::ORIGIN,
            header::HeaderName::from_static("x-request-id"),
        ]);

    if config.is_production() || config.cors_allow_credentials {
        let origins = config
            .allowed_origins
            .iter()
            .filter_map(|o| o.parse::<HeaderValue>().ok())
            .collect::<Vec<_>>();

        if origins.is_empty() {
            tracing::warn!("APP_ALLOWED_ORIGINS is empty; browser CORS requests will not be allowed");
        }
        layer = layer.allow_origin(AllowOrigin::list(origins));
    } else {
        layer = layer.allow_origin(Any);
    }

    if config.cors_allow_credentials {
        layer = layer.allow_credentials(true);
    }

    layer
}

#[cfg(feature = "ssr")]
fn governor_config(
    per_second: u64,
    burst_size: u32,
) -> std::sync::Arc<
    tower_governor::governor::GovernorConfig<
        tower_governor::key_extractor::SmartIpKeyExtractor,
        governor::middleware::StateInformationMiddleware,
    >,
> {
    tower_governor::governor::GovernorConfigBuilder::default()
        .key_extractor(tower_governor::key_extractor::SmartIpKeyExtractor)
        .per_second(per_second)
        .burst_size(burst_size)
        .use_headers()
        .finish()
        .expect("valid governor config")
        .into()
}

#[cfg(feature = "ssr")]
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c   => tracing::info!("shutdown signal received: Ctrl+C"),
        _ = terminate => tracing::info!("shutdown signal received: SIGTERM"),
    }
}

#[cfg(feature = "ssr")]
fn shell(options: leptos::config::LeptosOptions) -> impl leptos::IntoView {
    use leptos::prelude::*;
    use leptos_meta::*;
    use leptos_ui_project::app::App;

    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <link rel="stylesheet" href="/pkg/leptos-ui-project.css"/>

                <script>
                    "if(localStorage.getItem('darkmode')==='true'||(localStorage.getItem('darkmode')===null&&window.matchMedia('(prefers-color-scheme:dark)').matches)){document.documentElement.classList.add('dark')}"
                </script>

                <style>
                    "html.loading-screen,html.loading-screen body{background:#18181b !important}"
                    "#app-loading-screen{position:fixed;top:-100px;right:0;bottom:-100px;left:0;z-index:9999;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:1.5rem;background:#18181b;clip-path:ellipse(150% 150% at 50% 0%);transition:clip-path 1s cubic-bezier(.4,0,.2,1)}"
                    "#app-loading-screen svg{width:1.5rem;height:1.5rem;color:#a1a1aa}"
                    "#app-loading-screen svg line{animation:ios-spin 1s linear infinite}"
                    "#app-loading-screen svg line:nth-child(1){animation-delay:0s}"
                    "#app-loading-screen svg line:nth-child(2){animation-delay:-0.875s}"
                    "#app-loading-screen svg line:nth-child(3){animation-delay:-0.625s}"
                    "#app-loading-screen svg line:nth-child(4){animation-delay:-0.5s}"
                    "#app-loading-screen svg line:nth-child(5){animation-delay:-0.375s}"
                    "#app-loading-screen svg line:nth-child(6){animation-delay:-0.25s}"
                    "#app-loading-screen svg line:nth-child(7){animation-delay:-0.125s}"
                    "#app-loading-screen svg line:nth-child(8){animation-delay:0s}"
                    "@keyframes ios-spin{0%,39%,100%{opacity:0.2}40%{opacity:1}}"
                    "#app-loading-screen.slide-up{clip-path:ellipse(150% 0% at 50% 0%)}"
                </style>

                <script>
                    "(function(){try{if(sessionStorage.getItem('servora-loading-seen')==='true')return;sessionStorage.setItem('servora-loading-seen','true')}catch(e){}document.documentElement.classList.add('loading-screen');var l=document.createElement('div');l.id='app-loading-screen';l.innerHTML='<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\"><line x1=\"12\" y1=\"2\" x2=\"12\" y2=\"6\"/><line x1=\"16.24\" y1=\"7.76\" x2=\"19.07\" y2=\"4.93\"/><line x1=\"18\" y1=\"12\" x2=\"22\" y2=\"12\"/><line x1=\"16.24\" y1=\"16.24\" x2=\"19.07\" y2=\"19.07\"/><line x1=\"12\" y1=\"18\" x2=\"12\" y2=\"22\"/><line x1=\"4.93\" y1=\"19.07\" x2=\"7.76\" y2=\"16.24\"/><line x1=\"2\" y1=\"12\" x2=\"6\" y2=\"12\"/><line x1=\"4.93\" y1=\"4.93\" x2=\"7.76\" y2=\"7.76\"/></svg>';document.documentElement.appendChild(l);document.addEventListener('DOMContentLoaded',function(){setTimeout(function(){document.documentElement.classList.remove('loading-screen');l.classList.add('slide-up');setTimeout(function(){l.remove()},1000)},600)})})()"
                </script>

                <AutoReload options=options.clone()/>
                <HydrationScripts options=options.clone()/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[cfg(not(feature = "ssr"))]
fn main() {}
