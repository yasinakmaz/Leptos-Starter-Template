pub mod app;
pub mod components;
pub mod error_template;
pub mod pages;
pub mod server;
pub mod utils;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use app::App;

    // Better panic messages in the browser console
    console_error_panic_hook::set_once();

    leptos::mount::hydrate_body(App);
}
