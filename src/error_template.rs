use http::status::StatusCode;
use leptos::prelude::*;
use thiserror::Error;

#[derive(Clone, Debug, Error)]
pub enum AppError {
    #[error("Not Found")]
    NotFound,
}

impl AppError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            AppError::NotFound => StatusCode::NOT_FOUND,
        }
    }
}

#[component]
pub fn ErrorTemplate(
    #[prop(optional)] outside_errors: Option<Errors>,
    #[prop(optional)] errors: Option<RwSignal<Errors>>,
) -> impl IntoView {
    let errors = match outside_errors {
        Some(e) => RwSignal::new(e),
        None => match errors {
            Some(e) => e,
            None => panic!("No errors found and no outside_errors prop provided!"),
        },
    };

    let errors = move || {
        errors
            .get()
            .into_iter()
            .filter_map(|(_k, v)| v.downcast_ref::<AppError>().cloned())
            .collect::<Vec<AppError>>()
    };

    view! {
        <div class="min-h-screen flex items-center justify-center bg-slate-950">
            <div class="text-center space-y-4">
                <For
                    each=errors
                    key=|e| e.to_string()
                    children=|error| {
                        let error_string = error.to_string();
                        let status_code = error.status_code().to_string();
                        view! {
                            <div class="space-y-2">
                                <h1 class="text-6xl font-bold text-white">{status_code}</h1>
                                <p class="text-xl text-slate-400">{error_string}</p>
                            </div>
                        }
                    }
                />
                <a
                    href="/"
                    class="inline-block mt-6 px-6 py-3 rounded-md bg-violet-600 text-white font-medium hover:bg-violet-700 transition-colors"
                >
                    "Go Home"
                </a>
            </div>
        </div>
    }
}
