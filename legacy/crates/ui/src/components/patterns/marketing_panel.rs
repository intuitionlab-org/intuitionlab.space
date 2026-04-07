use dioxus::prelude::*;

#[component]
pub fn MarketingPanel(title: String, children: Element) -> Element {
    rsx! {
        section { class: "marketing-panel",
            h2 { class: "font-mono text-12 tracking-wide uppercase text-ink-secondary mb-6", "{title}" }
            {children}
        }
    }
}
