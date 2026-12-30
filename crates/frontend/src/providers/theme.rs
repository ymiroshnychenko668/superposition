use leptos::*;

// Run before the stylesheet so the first paint matches the user's preference.
pub const INIT_THEME: &str = r#"
    (() => {
        let theme;
        try { theme = localStorage.getItem("superposition.theme"); } catch {}
        if (theme !== "light" && theme !== "dark") {
            theme = matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
        }
        document.documentElement.dataset.theme = theme;
    })();
"#;

// The JSON viewer lives in a shadow root. Its Base16 palette inherits the console
// variables, so changing appearance keeps expanded nodes and searches intact.
pub const JSON_VIEWER_THEME: &str = r#"{
    "base00":"var(--surface)", "base01":"var(--canvas)", "base02":"var(--line)",
    "base03":"var(--muted)", "base04":"var(--muted)", "base05":"var(--ink)",
    "base06":"var(--ink)", "base07":"var(--ink)", "base08":"var(--danger)",
    "base09":"var(--accent)", "base0A":"var(--danger)", "base0B":"var(--number)",
    "base0C":"var(--number)", "base0D":"var(--muted)", "base0E":"var(--accent)",
    "base0F":"var(--number)"
}"#;

#[derive(Clone, Copy)]
pub struct Theme(RwSignal<bool>);

impl Theme {
    pub fn provide() {
        let dark = create_rw_signal(false);
        provide_context(Self(dark));
        // Effects only run in the browser. Read the pre-paint choice on hydration.
        create_effect(move |_| {
            if let Some(root) = document().document_element() {
                dark.set(root.get_attribute("data-theme").as_deref() == Some("dark"));
            }
        });
        create_effect(move |_| {
            monaco::sys::editor::set_theme(if dark.get() { "vs-dark" } else { "vs" });
        });
    }

    fn toggle(self) {
        let dark = !self.0.get_untracked();
        let mode = if dark { "dark" } else { "light" };
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-theme", mode);
        }
        self.0.set(dark);
        if let Ok(Some(storage)) = window().local_storage() {
            let _ = storage.set_item("superposition.theme", mode);
        }
    }
}

#[component]
pub fn ThemeToggle() -> impl IntoView {
    let theme: Theme = expect_context();
    view! {
        <button
            type="button"
            class="icon-button theme-toggle"
            aria-label="Dark mode"
            aria-pressed=move || theme.0.get().to_string()
            title=move || if theme.0.get() { "Use light mode" } else { "Use dark mode" }
            on:click=move |_| theme.toggle()
        >
            <i class="ri-moon-line" aria-hidden="true" />
            <i class="ri-sun-line" aria-hidden="true" />
        </button>
    }
}
