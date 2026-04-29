use leptos::prelude::*;
use leptos_router::hooks::use_location;

pub struct QUERY;

impl QUERY {
    pub const PAGE: &'static str = "page";
    pub const SEARCH: &'static str = "search";
    pub const SORT: &'static str = "sort";
    pub const ORDER: &'static str = "order";
    pub const LIMIT: &'static str = "limit";
    pub const TAB: &'static str = "tab";
}

pub struct QueryUtils;

impl QueryUtils {
    pub fn extract(key: String) -> impl Fn() -> Option<String> + Clone + 'static {
        let location = use_location();
        move || location.query.with(|map| map.get(&key).map(|v| v.clone()))
    }
}
