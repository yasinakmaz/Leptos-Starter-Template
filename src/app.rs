use crate::components::hooks::use_theme_mode::ThemeMode;
use crate::components::hooks::use_history::HistoryProvider;
use crate::error_template::{AppError, ErrorTemplate};
use crate::pages::{home::HomePage, login::LoginPage, not_found::NotFound};
use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{
    StaticSegment, WildcardSegment,
    components::{Route, Router, Routes},
};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let theme_mode = ThemeMode::init();

    view! {
        <Stylesheet id="leptos" href="/pkg/leptos-ui-project.css"/>
        <Title text="Servora"/>
        <Meta name="description" content="Servora Yeni Nesil Bakiye Sistemleri"/>
        <Meta name="theme-color" content="#0f172a"/>

        <Html {..} class=move || if theme_mode.is_dark() { "dark" } else { "" } />

        <Router>
            <HistoryProvider>
                <Routes fallback=|| {
                    let mut outside_errors = Errors::default();
                    outside_errors.insert_with_default_key(AppError::NotFound);
                    view! { <ErrorTemplate outside_errors/> }
                }>
                    <Route path=StaticSegment("/") view=HomePage/>
                    <Route path=StaticSegment("/login") view=LoginPage/>
                    <Route path=WildcardSegment("any") view=NotFound/>
                </Routes>
            </HistoryProvider>
        </Router>
    }
}
