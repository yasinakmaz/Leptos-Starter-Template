use icons::X;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_ui::tw_merge::tw_merge;

use crate::components::ui::{
    button::{ButtonSize, ButtonVariant},
    collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger},
    input::{Input, InputType},
    sheet::SheetClose,
    tooltip::{Tooltip, TooltipContent, TooltipPosition},
};

const SIDEBAR_GROUP_STORAGE_PREFIX: &str = "servora.sidebar.group";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SidebarIcon {
    Overview,
    Workflow,
    Components,
    Responsive,
    Theme,
    Analytics,
    Notes,
    Release,
    Library,
}

#[derive(Clone, PartialEq, Eq)]
pub struct SidebarItem {
    pub href: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub icon: SidebarIcon,
}

#[derive(Clone, PartialEq, Eq)]
pub struct SidebarGroup {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub icon: SidebarIcon,
    pub default_open: bool,
    pub items: Vec<SidebarItem>,
}

pub fn app_navigation_groups() -> Vec<SidebarGroup> {
    vec![
        SidebarGroup {
            id: "workspace",
            title: "Workspace",
            description: "Ana ekran ve uretim template'i",
            icon: SidebarIcon::Overview,
            default_open: true,
            items: vec![
                SidebarItem {
                    href: "/",
                    label: "Ana Sayfa",
                    description: "Genel bakis ve sistem ozeti",
                    icon: SidebarIcon::Overview,
                },
                SidebarItem {
                    href: "/page-template",
                    label: "Sayfa Template",
                    description: "Drawer, Kbd, Pressable ve breadcrumb",
                    icon: SidebarIcon::Notes,
                },
                SidebarItem {
                    href: "/login",
                    label: "Login",
                    description: "Split login ekran ornegi",
                    icon: SidebarIcon::Release,
                },
            ],
        }
    ]
}

#[component]
pub fn Sidebar(
    #[prop(default = vec![])] groups: Vec<SidebarGroup>,
    #[prop(optional)] collapsed: Option<RwSignal<bool>>,
) -> impl IntoView {
    let sidebar_signal = collapsed.unwrap_or_else(|| RwSignal::new(false));

    view! {
        <aside
            class=move || {
                tw_merge!(
                    "fixed left-0 top-14 z-30 hidden h-[calc(100dvh-3.5rem)] shrink-0 overflow-visible border-r border-border/60 bg-card/70 backdrop-blur lg:flex lg:flex-col",
                    if sidebar_signal.get() { "w-20" } else { "w-72" },
                    "transition-[width] duration-300"
                )
            }
        >
            <SidebarPanel groups=groups collapsed=sidebar_signal />
        </aside>
    }
}

#[component]
pub fn SidebarPanel(
    #[prop(default = vec![])] groups: Vec<SidebarGroup>,
    #[prop(optional)] collapsed: Option<RwSignal<bool>>,
    #[prop(default = false)] mobile: bool,
) -> impl IntoView {
    let search = RwSignal::new(String::new());
    let group_open_states = StoredValue::new(
        groups
            .iter()
            .map(|group| {
                (
                    group.id,
                    RwSignal::new(
                        read_bool_from_storage(&group_storage_key(group.id))
                            .unwrap_or(group.default_open),
                    ),
                )
            })
            .collect::<Vec<_>>(),
    );
    let stored_groups = StoredValue::new(groups);

    let is_collapsed = move || collapsed.map(|signal| signal.get()).unwrap_or(false) && !mobile;

    group_open_states.with_value(|states| {
        for (group_id, open_signal) in states.iter().copied() {
            Effect::new(move |_| {
                write_bool_to_storage(&group_storage_key(group_id), open_signal.get());
            });
        }
    });

    let filtered_groups = Memo::new(move |_| {
        let query = search.get().trim().to_ascii_lowercase();

        stored_groups.with_value(|group_list| {
            group_list
                .iter()
                .filter_map(|group| {
                    let group_matches = query.is_empty()
                        || contains(group.title, &query)
                        || contains(group.description, &query);

                    let items = if group_matches || query.is_empty() {
                        group.items.clone()
                    } else {
                        group
                            .items
                            .iter()
                            .filter(|item| {
                                contains(item.label, &query) || contains(item.description, &query)
                            })
                            .cloned()
                            .collect::<Vec<_>>()
                    };

                    (!items.is_empty()).then_some(SidebarGroup {
                        id: group.id,
                        title: group.title,
                        description: group.description,
                        icon: group.icon,
                        default_open: group.default_open,
                        items,
                    })
                })
                .collect::<Vec<_>>()
        })
    });

    view! {
        <div
            class=move || {
                tw_merge!(
                    "flex h-full min-h-0 flex-col gap-4 p-3",
                    if mobile { "w-full bg-card px-4 py-5" } else { "" },
                    if is_collapsed() { "items-center px-2.5" } else { "" }
                )
            }
        >
            <div
                class=move || {
                    tw_merge!(
                        "flex w-full items-center gap-3 rounded-xl border border-border/60 bg-background/80 px-3 py-2.5 shadow-sm",
                        if is_collapsed() { "justify-center px-0" } else { "" }
                    )
                }
            >
                <span class="flex size-9 shrink-0 items-center justify-center rounded-xl bg-primary text-primary-foreground shadow-sm">
                    <SidebarGlyph icon=SidebarIcon::Library class="size-5" />
                </span>

                <Show when=move || !is_collapsed()>
                    <div class="min-w-0">
                        <p class="truncate text-sm font-semibold text-foreground">"Servora Workspace"</p>
                        <p class="truncate text-xs text-muted-foreground">"Gezinme cubugu"</p>
                    </div>
                </Show>

                <Show when=move || mobile>
                    <SheetClose
                        class="ml-auto size-8 rounded-lg border border-border/60 bg-card/70 text-muted-foreground shadow-sm hover:bg-accent hover:text-accent-foreground"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                    >
                        <X class="size-4" />
                    </SheetClose>
                </Show>
            </div>

            <Show when=move || !is_collapsed()>
                <div class="relative">
                    <span class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-muted-foreground">
                        <SearchGlyph class="size-4" />
                    </span>
                    <Input
                        r#type=InputType::Search
                        bind_value=search
                        placeholder="Bolum veya baglanti ara"
                        class="h-10 rounded-xl border-border/60 bg-background/80 pl-10 text-sm shadow-sm"
                    />
                </div>
            </Show>

            <div class="min-h-0 flex-1 overflow-y-auto overflow-x-visible">
                <Show
                    when=move || !filtered_groups.get().is_empty()
                    fallback=move || {
                        view! {
                            <div class="rounded-xl border border-dashed border-border/80 bg-background/40 px-3 py-5 text-sm text-muted-foreground">
                                "Arama sonucu bulunamadi."
                            </div>
                        }
                    }
                >
                    <Show
                        when=move || !is_collapsed()
                        fallback=move || {
                            view! {
                                <div class="flex w-full flex-col items-center gap-2">
                                    <For
                                        each=move || filtered_groups.get()
                                        key=|group| group.id
                                        children=move |group| {
                                            let items = group.items.clone();

                                            view! {
                                                <div class="flex w-11 flex-col items-center rounded-xl border border-border/60 bg-background/75 p-1.5 shadow-sm">
                                                    <div class="mb-2 flex items-center justify-center text-muted-foreground">
                                                        <SidebarGlyph icon=group.icon class="size-4" />
                                                    </div>

                                                    <div class="flex flex-col gap-1">
                                                        <For
                                                            each=move || items.clone()
                                                            key=|item| item.href
                                                            children=move |item| {
                                                                view! { <SidebarLink item compact=true /> }
                                                            }
                                                        />
                                                    </div>
                                                </div>
                                            }
                                        }
                                    />
                                </div>
                            }
                        }
                    >
                        <div class="flex w-full flex-col gap-2">
                            <For
                                each=move || filtered_groups.get()
                                key=|group| group.id
                                children=move |group| {
                                    let item_count = group.items.len();
                                    let items = group.items.clone();
                                    let group_open = group_open_states
                                        .with_value(|states| {
                                            states
                                                .iter()
                                                .find(|(group_id, _)| *group_id == group.id)
                                                .map(|(_, open)| *open)
                                        })
                                        .unwrap_or_else(|| RwSignal::new(group.default_open));

                                    view! {
                                        <Collapsible
                                            open=group_open
                                            class="rounded-xl border border-border/60 bg-background/75 shadow-sm"
                                        >
                                            <CollapsibleTrigger class="flex w-full items-center gap-3 rounded-xl border border-transparent px-3 py-2.5 text-left transition-colors hover:border-border/80 hover:bg-accent/50 data-[state=open]:rounded-b-none">
                                                <span class="flex size-8 shrink-0 items-center justify-center rounded-lg bg-muted text-foreground">
                                                    <SidebarGlyph icon=group.icon class="size-4" />
                                                </span>

                                                <div class="min-w-0 flex-1">
                                                    <p class="truncate text-sm font-semibold text-foreground">
                                                        {group.title}
                                                    </p>
                                                    <p class="truncate text-xs text-muted-foreground">
                                                        {group.description}
                                                    </p>
                                                </div>

                                                <span class="rounded-full bg-muted px-2 py-0.5 text-[11px] font-medium text-muted-foreground">
                                                    {item_count}
                                                </span>
                                            </CollapsibleTrigger>

                                            <CollapsibleContent class="overflow-hidden">
                                                <div class="flex flex-col gap-1 px-1.5 pb-1.5 pt-1">
                                                    <For
                                                        each=move || items.clone()
                                                        key=|item| item.href
                                                        children=move |item| {
                                                            view! { <SidebarLink item compact=false /> }
                                                        }
                                                    />
                                                </div>
                                            </CollapsibleContent>
                                        </Collapsible>
                                    }
                                }
                            />
                        </div>
                    </Show>
                </Show>
            </div>
        </div>
    }
}

#[component]
fn SidebarLink(item: SidebarItem, #[prop(default = false)] compact: bool) -> impl IntoView {
    let link_class = move || {
        tw_merge!(
            "group flex w-full items-center gap-3 rounded-lg text-sm transition-all outline-none focus-visible:ring-2 focus-visible:ring-ring/50 hover:bg-accent/60 hover:text-accent-foreground",
            if compact {
                "justify-center px-0 py-2 text-muted-foreground"
            } else {
                "px-2.5 py-2 text-foreground/85"
            }
        )
    };

    let content = move || {
        view! {
            <>
                <span
                    class=move || {
                        tw_merge!(
                            "flex shrink-0 items-center justify-center rounded-lg border border-border/60 bg-background text-muted-foreground transition-colors group-hover:text-foreground",
                            if compact { "size-9" } else { "size-8" }
                        )
                    }
                >
                    <SidebarGlyph icon=item.icon class="size-4" />
                </span>

                <Show when=move || !compact>
                    <span class="min-w-0 flex-1">
                        <span class="block truncate font-medium">{item.label}</span>
                        <span class="block truncate text-xs text-muted-foreground">
                            {item.description}
                        </span>
                    </span>
                </Show>
            </>
        }
    };

    view! {
        <Tooltip class="block w-full">
            {if item.href.starts_with('/') {
                view! {
                    <A
                        href=item.href
                        attr:title=item.label
                        attr:aria-label=item.label
                        attr:class=link_class
                    >
                        {content()}
                    </A>
                }
                .into_any()
            } else {
                view! {
                    <a
                        href=item.href
                        title=item.label
                        aria-label=item.label
                        class=link_class
                    >
                        {content()}
                    </a>
                }
                .into_any()
            }}

            <TooltipContent
                position=if compact { TooltipPosition::Right } else { TooltipPosition::Top }
                class="rounded-lg border border-border/70 bg-popover px-3 py-2 text-popover-foreground shadow-xl"
            >
                <span class="block text-xs font-semibold">{item.label}</span>
                <span class="block text-[11px] text-muted-foreground">{item.description}</span>
            </TooltipContent>
        </Tooltip>
    }
}

#[component]
fn SearchGlyph(#[prop(optional, into)] class: String) -> impl IntoView {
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
            <circle cx="11" cy="11" r="7"></circle>
            <path d="m20 20-3.5-3.5"></path>
        </svg>
    }
}

#[component]
fn SidebarGlyph(icon: SidebarIcon, #[prop(optional, into)] class: String) -> impl IntoView {
    let paths = match icon {
        SidebarIcon::Overview => vec![
            r#"<rect x="3" y="3" width="8" height="8" rx="2"></rect>"#,
            r#"<rect x="13" y="3" width="8" height="5" rx="2"></rect>"#,
            r#"<rect x="13" y="10" width="8" height="11" rx="2"></rect>"#,
            r#"<rect x="3" y="13" width="8" height="8" rx="2"></rect>"#,
        ],
        SidebarIcon::Workflow => vec![
            r#"<path d="M4 6h16"></path>"#,
            r#"<path d="M4 12h10"></path>"#,
            r#"<path d="M4 18h13"></path>"#,
            r#"<path d="m16 9 4 3-4 3"></path>"#,
        ],
        SidebarIcon::Components => vec![
            r#"<path d="M12 3v18"></path>"#,
            r#"<path d="M3 12h18"></path>"#,
            r#"<rect x="4" y="4" width="6" height="6" rx="1.5"></rect>"#,
            r#"<rect x="14" y="14" width="6" height="6" rx="1.5"></rect>"#,
        ],
        SidebarIcon::Responsive => vec![
            r#"<rect x="3" y="5" width="13" height="14" rx="2"></rect>"#,
            r#"<rect x="18" y="8" width="3" height="8" rx="1"></rect>"#,
            r#"<path d="M7 9h5"></path>"#,
            r#"<path d="M7 13h3"></path>"#,
        ],
        SidebarIcon::Theme => vec![
            r#"<path d="M12 3a9 9 0 1 0 9 9c0-.4 0-.8-.1-1.2a6 6 0 0 1-7.7-7.7A9 9 0 0 0 12 3Z"></path>"#,
        ],
        SidebarIcon::Analytics => vec![
            r#"<path d="M4 20V10"></path>"#,
            r#"<path d="M10 20V4"></path>"#,
            r#"<path d="M16 20v-7"></path>"#,
            r#"<path d="M22 20v-4"></path>"#,
        ],
        SidebarIcon::Notes => vec![
            r#"<rect x="5" y="3" width="14" height="18" rx="2"></rect>"#,
            r#"<path d="M8 8h8"></path>"#,
            r#"<path d="M8 12h8"></path>"#,
            r#"<path d="M8 16h5"></path>"#,
        ],
        SidebarIcon::Release => vec![
            r#"<path d="M5 19c6.5-1 11.5-6 12.5-12.5"></path>"#,
            r#"<path d="M13 5h6v6"></path>"#,
            r#"<path d="m19 5-8 8"></path>"#,
        ],
        SidebarIcon::Library => vec![
            r#"<path d="M5 4h4v16H5z"></path>"#,
            r#"<path d="M10 4h4v16h-4z"></path>"#,
            r#"<path d="M15 6h4v14h-4z"></path>"#,
        ],
    };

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
            inner_html=paths.join("")
        />
    }
}

fn contains(text: &str, query: &str) -> bool {
    text.to_ascii_lowercase().contains(query)
}

fn group_storage_key(group_id: &str) -> String {
    format!("{SIDEBAR_GROUP_STORAGE_PREFIX}.{group_id}.open")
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
