use leptos::prelude::*;
use leptos_ui::tw_merge::tw_merge;

#[derive(Clone, Copy, Default)]
pub enum GridAlign {
    Start,
    Center,
    End,
    #[default]
    Stretch,
}

impl GridAlign {
    fn as_css_value(self) -> &'static str {
        match self {
            GridAlign::Start => "start",
            GridAlign::Center => "center",
            GridAlign::End => "end",
            GridAlign::Stretch => "stretch",
        }
    }
}

#[derive(Clone, Copy, Default)]
pub enum GridJustify {
    Start,
    Center,
    End,
    #[default]
    Stretch,
}

impl GridJustify {
    fn as_css_value(self) -> &'static str {
        match self {
            GridJustify::Start => "start",
            GridJustify::Center => "center",
            GridJustify::End => "end",
            GridJustify::Stretch => "stretch",
        }
    }
}

#[component]
pub fn Grid(
    children: Children,
    #[prop(default = false)] container: bool,
    #[prop(default = 12)] cols: u8,
    #[prop(default = 12)] xs: u8,
    #[prop(default = 0)] sm: u8,
    #[prop(default = 0)] md: u8,
    #[prop(default = 0)] lg: u8,
    #[prop(default = 0)] xl: u8,
    #[prop(default = 0)] xxl: u8,
    #[prop(optional)] gap: Option<u16>,
    #[prop(optional)] row_gap: Option<u16>,
    #[prop(optional)] column_gap: Option<u16>,
    #[prop(default = GridAlign::Stretch)] align: GridAlign,
    #[prop(default = GridJustify::Stretch)] justify: GridJustify,
    #[prop(default = false)] dense: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    if container {
        let class = tw_merge!("ui-grid", class);
        let style = container_style(cols, gap, row_gap, column_gap, align, justify);

        view! {
            <div
                data-grid="container"
                data-dense=if dense { "true" } else { "false" }
                class=class
                style=style
            >
                {children()}
            </div>
        }
        .into_any()
    } else {
        let class = tw_merge!("ui-grid__item", class);
        let style = item_style(xs, sm, md, lg, xl, xxl);

        view! {
            <div data-grid="item" class=class style=style>
                {children()}
            </div>
        }
        .into_any()
    }
}

fn container_style(
    cols: u8,
    gap: Option<u16>,
    row_gap: Option<u16>,
    column_gap: Option<u16>,
    align: GridAlign,
    justify: GridJustify,
) -> String {
    let cols = clamp(cols, 1, 12);
    let gap = px(gap.unwrap_or(24));
    let row_gap = row_gap.map(px).unwrap_or_else(|| gap.clone());
    let column_gap = column_gap.map(px).unwrap_or_else(|| gap.clone());

    format!(
        "--ui-grid-cols:{cols};--ui-grid-gap:{gap};--ui-grid-row-gap:{row_gap};--ui-grid-column-gap:{column_gap};--ui-grid-align:{};--ui-grid-justify:{};",
        align.as_css_value(),
        justify.as_css_value(),
    )
}

fn item_style(xs: u8, sm: u8, md: u8, lg: u8, xl: u8, xxl: u8) -> String {
    let mut style = String::new();
    style.push_str(&format!("--ui-grid-span-xs:{};", clamp(xs, 1, 12)));
    push_breakpoint_span(&mut style, "sm", sm);
    push_breakpoint_span(&mut style, "md", md);
    push_breakpoint_span(&mut style, "lg", lg);
    push_breakpoint_span(&mut style, "xl", xl);
    push_breakpoint_span(&mut style, "xxl", xxl);
    style
}

fn push_breakpoint_span(style: &mut String, breakpoint: &str, span: u8) {
    if span > 0 {
        style.push_str(&format!(
            "--ui-grid-span-{breakpoint}:{};",
            clamp(span, 1, 12)
        ));
    }
}

fn clamp(value: u8, min: u8, max: u8) -> u8 {
    value.clamp(min, max)
}

fn px(value: u16) -> String {
    format!("{value}px")
}
