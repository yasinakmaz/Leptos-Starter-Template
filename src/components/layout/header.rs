use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::ui::theme_toggle::ThemeToggle;

#[component]
pub fn Header(
    #[prop(optional)] sidebar_collapsed: Option<RwSignal<bool>>,
    children: Children,
) -> impl IntoView {
    let has_sidebar_toggle = sidebar_collapsed.is_some();
    let sidebar_signal = sidebar_collapsed;

    view! {
        <header class="fixed inset-x-0 top-0 z-40 border-b border-border/60 bg-background/90 backdrop-blur supports-[backdrop-filter]:bg-background/80">
            <div class="flex h-14 items-center gap-3 px-4 sm:px-5 lg:px-6">
                <div class="flex items-center gap-2 lg:hidden">
                    {children()}
                </div>

                <Show when=move || has_sidebar_toggle>
                    <button
                        type="button"
                        class="hidden lg:inline-flex lg:size-9 lg:items-center lg:justify-center lg:rounded-lg lg:border lg:border-border/60 lg:bg-card lg:text-foreground lg:shadow-sm lg:transition-colors lg:hover:bg-accent lg:hover:text-accent-foreground"
                        on:click=move |_| {
                            if let Some(signal) = sidebar_signal {
                                signal.update(|value| *value = !*value);
                            }
                        }
                        aria-label="Toggle sidebar"
                    >
                        <svg
                            xmlns="http://www.w3.org/2000/svg"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.8"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            class="size-4"
                        >
                            <rect x="3" y="4" width="18" height="16" rx="2"></rect>
                            <path d="M9 4v16"></path>
                            <path d="m14.5 10 2.5 2-2.5 2"></path>
                        </svg>
                    </button>
                </Show>

                <div class="min-w-0 flex-1">
                    <A href="/" attr:class="block truncate text-base font-semibold text-foreground">
                        "Servora"
                    </A>
                    <p class="hidden text-xs text-muted-foreground md:block">
                        "Yeni Nesil Bakiye Sistemleri"
                    </p>
                </div>

                <div class="flex items-center gap-2 rounded-full border border-border/60 bg-card px-1.5 py-1 shadow-sm">
                    <ThemeToggle />
                </div>
            </div>
        </header>
    }
}
