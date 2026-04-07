use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn WorkspaceHero(
    eyebrow: String,
    title: String,
    summary: String,
    facts: Vec<String>,
    primary_label: String,
    primary_to: Route,
    secondary_label: String,
    secondary_to: Route,
) -> Element {
    rsx! {
        section { class: "workspace-hero",
            p { class: "workspace-hero-eyebrow", "{eyebrow}" }
            h2 { class: "workspace-hero-title zh", "{title}" }
            p { class: "workspace-hero-summary zh", "{summary}" }
            div { class: "workspace-hero-actions",
                Link {
                    to: primary_to,
                    class: "service-link-primary zh",
                    "{primary_label}"
                }
                Link {
                    to: secondary_to,
                    class: "service-link-secondary zh",
                    "{secondary_label}"
                }
            }
            div { class: "workspace-hero-facts",
                for fact in facts.into_iter() {
                    p { class: "workspace-hero-fact zh", "{fact}" }
                }
            }
        }
    }
}
