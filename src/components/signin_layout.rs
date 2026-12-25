use crate::icons::{lucide, Icon};
use crate::theme::{toggle_theme, use_theme, Theme};
use dioxus::prelude::*;

const LOGO: Asset = asset!("/assets/logo.svg");

#[component]
#[allow(non_snake_case)]
pub fn SigninLayout() -> Element {
    let theme = use_theme();

    rsx! {
        header { class: "w-full max-w-7xl mx-auto p-2 flex items-center justify-between px-8 py-6",
            div { class: "flex items-center gap-2",
                img { src: LOGO, class: "aspect-squer w-11 shadow-lg shadow-teal-500/20 rounded-2xl" }
                div { class: "leading-none flex flex-col",
                    span { class: "block font-black text-[21px] dark:text-white",
                        "My"
                        span { class: "text-teal-600 dark:text-teal-300", "Sing" }
                    }
                    span { class: "mt-1 block text-[9px] font-semibold tracking-[.24em] text-slate-400 uppercase",
                        "your space. your sound."
                    }
                }
            }
            div { class: "flex items-center gap-5",
                p { class: "hidden md:inline text-xs font-medium text-slate-500 dark:text-slate-400",
                    "A simpler, more personal experience"
                }
                button {
                    class: "flex h-10 w-10 items-center justify-center rounded-xl border border-slate-200 bg-white/80 text-slate-600 shadow-sm transition hover:-translate-y-0.5 hover:border-teal-300 hover:text-teal-700 dark:border-slate-700/80 dark:bg-slate-900/70 dark:text-slate-300 dark:hover:border-teal-500 dark:hover:text-teal-300",
                    onclick: move |_| toggle_theme(theme),
                    Icon {
                        data: match theme() {
                            Theme::Light => lucide::Sun,
                            Theme::Dark => lucide::Moon,
                            Theme::System => lucide::SunMoon,
                        }
                    }
                }
            }
        }
    }
}
