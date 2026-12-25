use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Light,
    Dark,
    System,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }
}

pub fn use_theme() -> Signal<Theme> {
    let mut theme = use_signal(|| Theme::System);
    let mut initialized = use_signal(|| false);

    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                    const saved = localStorage.getItem("theme") || "system";

                    const isDark = saved === "dark" ||
                        (saved === "system" &&
                         window.matchMedia("(prefers-color-scheme: dark)").matches);

                    document.documentElement.classList.toggle("dark", isDark);

                    dioxus.send(saved);
                "#,
            );

            if let Ok(value) = eval.recv::<String>().await {
                theme.set(Theme::from_str(&value));
                initialized.set(true);
            }
        });
    });

    use_effect(move || {
        if !initialized() {
            return;
        }

        let current = theme();

        let js = format!(
            r#"
                const theme = "{}";

                const isDark = theme === "dark" ||
                    (theme === "system" &&
                     window.matchMedia("(prefers-color-scheme: dark)").matches);

                document.documentElement.classList.toggle("dark", isDark);
                localStorage.setItem("theme", theme);
            "#,
            current.as_str()
        );

        document::eval(&js);
    });

    theme
}

pub fn toggle_theme(mut theme: Signal<Theme>) {
    theme.set(match theme() {
        Theme::Light => Theme::Dark,
        Theme::Dark => Theme::System,
        Theme::System => Theme::Light,
    });
}
