use leptos::context::Provider;
use leptos::html;
use leptos::portal::Portal;
use leptos::prelude::*;
use leptos_ui::tw_merge::tw_merge;

#[derive(Clone, Copy, Default)]
struct TooltipRect {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    width: f64,
    height: f64,
}

#[derive(Clone, Copy)]
struct TooltipContext {
    open: RwSignal<bool>,
    rect: RwSignal<TooltipRect>,
}

#[component]
pub fn Tooltip(children: Children, #[prop(into, optional)] class: String) -> impl IntoView {
    let node_ref = NodeRef::<html::Div>::new();
    let open = RwSignal::new(false);
    let rect = RwSignal::new(TooltipRect::default());
    let context = TooltipContext { open, rect };

    let update_rect = move || {
        if let Some(node) = node_ref.get() {
            let bounds = node.get_bounding_client_rect();

            rect.set(TooltipRect {
                left: bounds.left(),
                top: bounds.top(),
                right: bounds.right(),
                bottom: bounds.bottom(),
                width: bounds.width(),
                height: bounds.height(),
            });
        }
    };

    let merged_class = tw_merge!(
        "inline-block relative mx-0 whitespace-nowrap transition-all duration-300 ease-in-out my-[5px]",
        class
    );

    view! {
        <Provider value=context>
            <div
                node_ref=node_ref
                class=merged_class
                on:mouseenter=move |_| {
                    update_rect();
                    open.set(true);
                }
                on:mouseleave=move |_| open.set(false)
                on:focusin=move |_| {
                    update_rect();
                    open.set(true);
                }
                on:focusout=move |_| open.set(false)
            >
                {children()}
            </div>
        </Provider>
    }
}

#[derive(Clone, Copy, Default, strum::Display, strum::AsRefStr)]
pub enum TooltipPosition {
    #[default]
    Top,
    Left,
    Right,
    Bottom,
}

#[component]
pub fn TooltipContent(
    #[prop(into, optional)] class: String,
    #[prop(default = TooltipPosition::default())] position: TooltipPosition,
    children: ChildrenFn,
) -> impl IntoView {
    let context = expect_context::<TooltipContext>();
    const SHARED_TRANSITION_CLASSES: &str = "fixed z-[2147483647] pointer-events-none transition-opacity duration-150";

    let position_class = match position {
        TooltipPosition::Top => "-translate-x-1/2 -translate-y-[calc(100%+0.5rem)]",
        TooltipPosition::Right => "translate-x-2 -translate-y-1/2",
        TooltipPosition::Bottom => "-translate-x-1/2 translate-y-2",
        TooltipPosition::Left => "-translate-x-[calc(100%+0.5rem)] -translate-y-1/2",
    };

    let arrow_position_class = match position {
        TooltipPosition::Top => "-translate-x-1/2 -translate-y-full border-t-foreground/90",
        TooltipPosition::Right => "translate-x-1 -translate-y-1/2 border-r-foreground/90",
        TooltipPosition::Bottom => "-translate-x-1/2 translate-y-1 border-b-foreground/90",
        TooltipPosition::Left => "-translate-x-full -translate-y-1/2 border-l-foreground/90",
    };

    let tooltip_class = tw_merge!(
        SHARED_TRANSITION_CLASSES,
        "py-2 px-2.5 text-xs whitespace-nowrap shadow-lg text-background bg-foreground/90",
        class,
        position_class,
    );

    let arrow_base_class = StoredValue::new(tw_merge!(
        "fixed z-[2147483647] pointer-events-none bg-transparent border-transparent border-6 transition-opacity duration-150",
        arrow_position_class,
    ));

    let content_base_class = StoredValue::new(tooltip_class);

    let tooltip_style = move || {
        let rect = context.rect.get();
        let (left, top) = match position {
            TooltipPosition::Top => (rect.left + rect.width / 2.0, rect.top),
            TooltipPosition::Right => (rect.right, rect.top + rect.height / 2.0),
            TooltipPosition::Bottom => (rect.left + rect.width / 2.0, rect.bottom),
            TooltipPosition::Left => (rect.left, rect.top + rect.height / 2.0),
        };

        format!("left:{left:.2}px;top:{top:.2}px;")
    };

    let arrow_style = move || {
        let rect = context.rect.get();
        let (left, top) = match position {
            TooltipPosition::Top => (rect.left + rect.width / 2.0, rect.top),
            TooltipPosition::Right => (rect.right, rect.top + rect.height / 2.0),
            TooltipPosition::Bottom => (rect.left + rect.width / 2.0, rect.bottom),
            TooltipPosition::Left => (rect.left, rect.top + rect.height / 2.0),
        };

        format!("left:{left:.2}px;top:{top:.2}px;")
    };

    view! {
        <Portal>
            <div
                data-name="TooltipArrow"
                data-position=position.to_string()
                class=move || {
                    tw_merge!(
                        arrow_base_class.get_value(),
                        if context.open.get() { "opacity-100" } else { "opacity-0" }
                    )
                }
                style=arrow_style
            />
            <div
                data-name="TooltipContent"
                data-position=position.to_string()
                class=move || {
                    tw_merge!(
                        content_base_class.get_value(),
                        if context.open.get() { "opacity-100" } else { "opacity-0" }
                    )
                }
                style=tooltip_style
            >
                {children()}
            </div>
        </Portal>
    }
}

#[component]
pub fn TooltipProvider() -> impl IntoView {}
