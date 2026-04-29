/// Static asset serving for /pkg/* (WASM, CSS, JS bundles).
///
/// Used in main.rs via:
///   .nest_service("/pkg", build_static_service())
///
/// The `CARGO_MANIFEST_DIR` macro expands at compile time — call this function
/// from the same crate (leptos-ui-project), not from a library crate.
#[cfg(feature = "ssr")]
pub fn build_static_service(
    pkg_dir: &'static str,
) -> tower_http::services::ServeDir {
    // Cache headers are applied via SetResponseHeaderLayer in main.rs
    // to keep this function's signature simple.
    tower_http::services::ServeDir::new(pkg_dir)
}
