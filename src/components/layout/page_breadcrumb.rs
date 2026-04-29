use leptos::prelude::*;

use crate::components::{
    hooks::use_history::use_history,
    ui::breadcrumb::{
        Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
        BreadcrumbSeparator,
    },
};

#[component]
pub fn PageBreadcrumb(
    current_label: &'static str,
    current_href: &'static str,
) -> impl IntoView {
    let history = use_history();
    let recent_routes = history.recent_routes(2);

    view! {
        <Breadcrumb attr:aria-label="Breadcrumb" class="min-w-0">
            <BreadcrumbList class="gap-1 text-xs sm:gap-1.5">
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="/" class="font-medium text-muted-foreground hover:text-foreground">
                        "Ana Sayfa"
                    </BreadcrumbLink>
                </BreadcrumbItem>

                <For
                    each=move || {
                        recent_routes
                            .get()
                            .into_iter()
                            .filter(move |route| route != current_href)
                            .collect::<Vec<_>>()
                    }
                    key=|route| route.clone()
                    children=move |route| {
                        let href = route.clone();
                        let label = route_label(&route);

                        view! {
                            <BreadcrumbSeparator />
                            <BreadcrumbItem>
                                <BreadcrumbLink attr:href=href class="font-medium text-muted-foreground hover:text-foreground">
                                    {label}
                                </BreadcrumbLink>
                            </BreadcrumbItem>
                        }
                    }
                />

                <Show when=move || current_href != "/">
                    <BreadcrumbSeparator />
                    <BreadcrumbItem>
                        <BreadcrumbPage class="max-w-[18rem] truncate text-xs font-medium">
                            {current_label}
                        </BreadcrumbPage>
                    </BreadcrumbItem>
                </Show>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

fn route_label(route: &str) -> String {
    let path = route.split(['?', '#']).next().unwrap_or(route);

    match path {
        "/" => "Ana Sayfa".to_string(),
        "/page-template" => "Sayfa Template".to_string(),
        _ => path
            .trim_matches('/')
            .split('/')
            .filter(|part| !part.is_empty())
            .map(|part| {
                let mut chars = part.replace('-', " ").chars().collect::<Vec<_>>();
                if let Some(first) = chars.first_mut() {
                    first.make_ascii_uppercase();
                }
                chars.into_iter().collect::<String>()
            })
            .collect::<Vec<_>>()
            .join(" / "),
    }
}
