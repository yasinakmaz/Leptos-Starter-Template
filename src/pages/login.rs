use icons::{Eye, EyeOff, GalleryVerticalEnd, Github};
use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::ui::{
    button::{Button, ButtonVariant},
    input::{Input, InputType},
    label::Label,
};

#[component]
pub fn LoginPage() -> impl IntoView {
    let show_password = RwSignal::new(false);
    let password_input_ref = NodeRef::<leptos::html::Input>::new();

    let toggle_password_visibility = move |_| {
        show_password.update(|value| *value = !*value);

        if let Some(input) = password_input_ref.get() {
            input.set_type(if show_password.get_untracked() {
                "text"
            } else {
                "password"
            });
        }
    };

    view! {
        <main class="grid min-h-svh bg-background text-foreground lg:grid-cols-2">
            <section class="flex flex-col gap-4 p-6 md:p-10">
                <div class="flex justify-center gap-2 md:justify-start">
                    <A href="/" attr:class="flex items-center gap-2 font-medium text-foreground">
                        <div class="flex size-6 items-center justify-center rounded-md bg-primary text-primary-foreground">
                            <GalleryVerticalEnd class="size-4" />
                        </div>
                        "Servora"
                    </A>
                </div>

                <div class="flex flex-1 items-center justify-center">
                    <div class="w-full max-w-xs">
                        <form
                            class="flex flex-col gap-6"
                            on:submit=move |event| event.prevent_default()
                        >
                            <div class="flex flex-col items-center gap-2 text-center">
                                <h1 class="text-2xl font-bold">"Login to your account"</h1>
                                <p class="text-balance text-sm text-muted-foreground">
                                    "Enter your email below to login to your account"
                                </p>
                            </div>

                            <div class="grid gap-6">
                                <div class="grid gap-3">
                                    <Label html_for="email">"Email"</Label>
                                    <Input
                                        r#type=InputType::Email
                                        id="email"
                                        autocomplete="username"
                                        placeholder="m@example.com"
                                        required=true
                                    />
                                </div>

                                <div class="grid gap-3">
                                    <div class="flex items-center">
                                        <Label html_for="password">"Password"</Label>
                                        <a
                                            href="#"
                                            class="ml-auto text-sm underline-offset-4 hover:underline"
                                        >
                                            "Forgot your password?"
                                        </a>
                                    </div>

                                    <div class="relative">
                                        <Input
                                            node_ref=password_input_ref
                                            r#type=InputType::Password
                                            id="password"
                                            autocomplete="current-password"
                                            minlength=8
                                            required=true
                                            class="pr-10"
                                        />
                                        <button
                                            type="button"
                                            class="absolute right-3 top-1/2 -translate-y-1/2 text-muted-foreground transition-colors hover:text-foreground"
                                            aria-label=move || {
                                                if show_password.get() {
                                                    "Hide password"
                                                } else {
                                                    "Show password"
                                                }
                                            }
                                            on:click=toggle_password_visibility
                                        >
                                            {move || {
                                                if show_password.get() {
                                                    view! {
                                                        <>
                                                            <EyeOff class="size-4" />
                                                            <span class="sr-only">"Hide password"</span>
                                                        </>
                                                    }
                                                        .into_any()
                                                } else {
                                                    view! {
                                                        <>
                                                            <Eye class="size-4" />
                                                            <span class="sr-only">"Show password"</span>
                                                        </>
                                                    }
                                                        .into_any()
                                                }
                                            }}
                                        </button>
                                    </div>
                                </div>

                                <Button class="w-full" attr:r#type="submit">
                                    "Login"
                                </Button>

                                <div class="relative text-center text-sm after:absolute after:inset-0 after:top-1/2 after:z-0 after:flex after:items-center after:border-t after:border-border">
                                    <span class="relative z-10 bg-background px-2 text-muted-foreground">
                                        "Or continue with"
                                    </span>
                                </div>

                                <Button variant=ButtonVariant::Outline class="w-full">
                                    <Github class="size-4" />
                                    <span>"Login with GitHub"</span>
                                </Button>
                            </div>

                            <div class="text-center text-sm">
                                "Don't have an account? "
                                <a href="#" class="underline underline-offset-4">
                                    "Sign up"
                                </a>
                            </div>
                        </form>
                    </div>
                </div>
            </section>

            <section class="relative hidden overflow-hidden bg-muted lg:block">
                <div class="absolute inset-0 bg-[radial-gradient(circle_at_20%_20%,rgba(189,73,1,0.45),transparent_30%),radial-gradient(circle_at_80%_30%,rgba(255,255,255,0.18),transparent_24%),linear-gradient(135deg,#09090b_0%,#18181b_48%,#2a1207_100%)]" />
                <div class="absolute inset-0 opacity-35 [background-image:linear-gradient(rgba(255,255,255,.08)_1px,transparent_1px),linear-gradient(90deg,rgba(255,255,255,.08)_1px,transparent_1px)] [background-size:44px_44px]" />
                <div class="relative flex h-full items-end p-10 text-white">
                    <div class="max-w-md space-y-3">
                        <p class="text-sm font-medium uppercase text-white/60">
                            "Servora Workspace"
                        </p>
                        <h2 class="text-4xl font-semibold leading-tight">
                            "Secure access for modern balance operations."
                        </h2>
                        <p class="text-sm leading-6 text-white/70">
                            "Monitor teams, workflows and customer activity from a focused account dashboard."
                        </p>
                    </div>
                </div>
            </section>
        </main>
    }
}
