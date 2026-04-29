use leptos::prelude::*;

use crate::components::{
    layout::{app_shell::AppShell, page_breadcrumb::PageBreadcrumb},
};

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <AppShell>
            <PageBreadcrumb current_label="Ana Sayfa" current_href="/" />


        </AppShell>
    }
}