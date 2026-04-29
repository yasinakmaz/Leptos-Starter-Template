use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::layout::{app_shell::AppShell, page_breadcrumb::PageBreadcrumb};

#[component]
pub fn NotFound() -> impl IntoView {
    #[cfg(feature = "ssr")]
    {
        let resp = expect_context::<leptos_axum::ResponseOptions>();
        resp.set_status(http::StatusCode::NOT_FOUND);
    }

    view! {
        <AppShell>
            <PageBreadcrumb current_label="Sayfa Bulunamadi" current_href="/404" />

            <section class="flex min-h-[52vh] items-center justify-center rounded-2xl border border-border/60 bg-card/85 p-6 text-center shadow-sm">
                <div class="max-w-md space-y-3">
                    <p class="text-xs font-medium uppercase text-muted-foreground">"404"</p>
                    <h1 class="text-3xl font-semibold text-foreground">"Sayfa bulunamadi"</h1>
                    <p class="text-sm leading-6 text-muted-foreground">
                        "Aradigin sayfa tasinmis, silinmis veya henuz olusturulmamis olabilir."
                    </p>
                    <A
                        href="/"
                        attr:class="mt-3 inline-flex h-9 items-center justify-center rounded-lg bg-primary px-4 text-sm font-medium text-primary-foreground shadow-sm transition-colors hover:bg-primary/90"
                    >
                        "Ana Sayfaya Don"
                    </A>
                </div>
            </section>
        </AppShell>
    }
}
