use icons::X;
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, closure::Closure};
use leptos_ui::clx;
use leptos_ui::tw_merge::tw_merge;

use super::button::ButtonSize;
use crate::components::hooks::use_random::use_random_id_for;
use crate::components::ui::button::{Button, ButtonVariant};

mod components {
    use super::*;
    clx! {SheetHeader, div, "flex flex-col gap-0.5 p-4"}
    clx! {SheetTitle, h2, "font-bold text-2xl"}
    clx! {SheetDescription, p, "text-muted-foreground"}
    clx! {SheetBody, div, "flex flex-col gap-4"}
    clx! {SheetFooter, footer, "mt-auto flex flex-col gap-2 p-4"}
}

pub use components::*;

/* ========================================================== */
/*                     ✨ CONTEXT ✨                          */
/* ========================================================== */

#[derive(Clone)]
pub struct SheetContext {
    pub target_id: String,
    pub is_open: RwSignal<bool>,
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

pub type SheetVariant = ButtonVariant;
pub type SheetSize = ButtonSize;

#[component]
pub fn Sheet(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = SheetContext {
        target_id: use_random_id_for("sheet"),
        is_open: RwSignal::new(false),
    };

    let merged_class = tw_merge!("", class);

    view! {
        <Provider value=ctx>
            <div data-name="Sheet" class=merged_class>
                {children()}
            </div>
        </Provider>
    }
}

#[component]
pub fn SheetTrigger(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[prop(default = ButtonSize::Default)] size: ButtonSize,
) -> impl IntoView {
    let ctx = expect_context::<SheetContext>();
    let target_id = ctx.target_id.clone();
    let trigger_id = format!("trigger_{}", target_id);
    let is_open = ctx.is_open;

    view! {
        <Button
            class=class
            attr:id=trigger_id
            attr:data-sheet-trigger=target_id
            variant=variant
            size=size
            on:click=move |_| is_open.set(true)
        >
            {children()}
        </Button>
    }
}

#[component]
pub fn SheetClose(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[prop(default = ButtonSize::Default)] size: ButtonSize,
) -> impl IntoView {
    let ctx = expect_context::<SheetContext>();
    let target_id = ctx.target_id.clone();
    let is_open = ctx.is_open;

    view! {
        <Button
            class=class
            attr:data-sheet-close=target_id
            attr:aria-label="Close sheet"
            variant=variant
            size=size
            on:click=move |_| is_open.set(false)
        >
            {children()}
        </Button>
    }
}

#[component]
pub fn SheetContent(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(default = SheetDirection::Right)] direction: SheetDirection,
    #[prop(default = true)] show_close_button: bool,
) -> impl IntoView {
    let ctx = expect_context::<SheetContext>();
    let target_id = ctx.target_id.clone();
    let backdrop_id = format!("{}_backdrop", target_id);
    let is_open = ctx.is_open;

    Effect::new(move |_| {
        let Some(document) = window().document() else {
            return;
        };

        let handler = Closure::<dyn Fn(web_sys::KeyboardEvent)>::new({
            let is_open = is_open;
            move |event: web_sys::KeyboardEvent| {
                if event.key() == "Escape" && is_open.get_untracked() {
                    event.prevent_default();
                    is_open.set(false);
                }
            }
        });

        let _ =
            document.add_event_listener_with_callback("keydown", handler.as_ref().unchecked_ref());
        handler.forget();
    });

    view! {
        <div
            data-name="SheetBackdrop"
            id=backdrop_id
            class=move || {
                tw_merge!(
                    "fixed inset-0 z-60 bg-black/50 transition-opacity duration-200",
                    if is_open.get() {
                        "pointer-events-auto opacity-100"
                    } else {
                        "pointer-events-none opacity-0"
                    }
                )
            }
            data-state=move || if is_open.get() { "open" } else { "closed" }
            on:click=move |_| is_open.set(false)
        />

        <div
            data-name="SheetContent"
            id=target_id
            class=move || {
                let state_class = if is_open.get() {
                    "pointer-events-auto translate-x-0 translate-y-0".to_string()
                } else {
                    tw_merge!("pointer-events-none", direction.closed_class())
                };

                tw_merge!(
                    "fixed z-100 overflow-y-auto overscroll-y-contain bg-card p-6 shadow-lg transition-transform duration-300 will-change-transform",
                    direction.initial_position(),
                    state_class,
                    class.clone()
                )
            }
            data-direction=direction.to_string()
            data-state=move || if is_open.get() { "open" } else { "closed" }
            aria-hidden=move || (!is_open.get()).to_string()
        >
            <Show when=move || show_close_button>
                <button
                    type="button"
                    class="absolute right-4 top-4 rounded-sm p-1 focus:outline-none focus:ring-2 focus:ring-ring focus:ring-offset-2 [&_svg:not([class*='size-'])]:size-4"
                    aria-label="Close sheet"
                    on:click=move |_| is_open.set(false)
                >
                    <span class="hidden">"Close Sheet"</span>
                    <X />
                </button>
            </Show>

            {children()}
        </div>
    }
}

/* ========================================================== */
/*                     ✨ ENUM ✨                             */
/* ========================================================== */

#[derive(Clone, Copy, strum::AsRefStr, strum::Display)]
pub enum SheetDirection {
    Right,
    Left,
    Top,
    Bottom,
}

impl SheetDirection {
    fn closed_class(self) -> &'static str {
        match self {
            SheetDirection::Right => "translate-x-full",
            SheetDirection::Left => "-translate-x-full",
            SheetDirection::Top => "-translate-y-full",
            SheetDirection::Bottom => "translate-y-full",
        }
    }

    fn initial_position(self) -> &'static str {
        match self {
            SheetDirection::Right => "top-0 right-0 h-full w-[400px]",
            SheetDirection::Left => "top-0 left-0 h-full w-[400px]",
            SheetDirection::Top => "top-0 left-0 h-[400px] w-full",
            SheetDirection::Bottom => "bottom-0 left-0 h-[400px] w-full",
        }
    }
}
