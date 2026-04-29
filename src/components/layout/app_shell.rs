use leptos::prelude::*;

use crate::components::{
    layout::{
        header::Header,
        sidebar::{Sidebar, SidebarPanel, app_navigation_groups},
    },
    ui::{
        button::{ButtonSize, ButtonVariant},
        sheet::{Sheet, SheetContent, SheetDirection, SheetTrigger},
    },
};

const SIDEBAR_COLLAPSED_STORAGE_KEY: &str = "servora.sidebar.collapsed";

#[component]
pub fn AppShell(children: Children) -> impl IntoView {
    let sidebar_collapsed = RwSignal::new(
        read_bool_from_storage(SIDEBAR_COLLAPSED_STORAGE_KEY).unwrap_or(false),
    );
    let groups = app_navigation_groups();
    let mobile_groups = groups.clone();

    Effect::new(move |_| {
        write_bool_to_storage(SIDEBAR_COLLAPSED_STORAGE_KEY, sidebar_collapsed.get());
    });

    view! {
        <div class="min-h-screen bg-background text-foreground">
            <Sheet>
                <Header sidebar_collapsed=sidebar_collapsed>
                    <SheetTrigger
                        class="size-9 rounded-lg border border-border/60 bg-card text-foreground shadow-sm lg:hidden"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                    >
                        <MenuGlyph class="size-4" />
                    </SheetTrigger>
                </Header>

                <div class="flex items-start pt-14">
                    <Sidebar groups=groups collapsed=sidebar_collapsed />

                    <SheetContent
                        direction=SheetDirection::Left
                        show_close_button=false
                        class="w-[86vw] max-w-xs border-r border-border/60 bg-card p-0 lg:hidden"
                    >
                        <SidebarPanel groups=mobile_groups mobile=true />
                    </SheetContent>

                    <main
                        class=move || {
                            if sidebar_collapsed.get() {
                                "min-w-0 flex-1 transition-[margin] duration-300 lg:ml-20"
                            } else {
                                "min-w-0 flex-1 transition-[margin] duration-300 lg:ml-72"
                            }
                        }
                    >
                        <div class="mx-auto flex w-full max-w-6xl flex-col gap-6 p-4 sm:p-5 lg:p-6">
                            {children()}
                        </div>
                    </main>
                </div>
            </Sheet>
        </div>
    }
}

fn read_bool_from_storage(key: &str) -> Option<bool> {
    #[cfg(target_arch = "wasm32")]
    {
        window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|storage| storage.get(key).ok())
            .flatten()
            .and_then(|value| value.parse::<bool>().ok())
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = key;
        None
    }
}

fn write_bool_to_storage(key: &str, value: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(storage) = window().local_storage().ok().flatten() {
            storage.set(key, value.to_string().as_str()).ok();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (key, value);
    }
}

#[component]
fn MenuGlyph(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
            class=class
        >
            <path d="M4 7h16"></path>
            <path d="M4 12h16"></path>
            <path d="M4 17h16"></path>
        </svg>
    }
}
