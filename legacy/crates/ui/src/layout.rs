use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn SiteLayout() -> Element {
    let route = use_route::<Route>();
    rsx! {
        Nav { current: route.clone() }
        main {
            SuspenseBoundary {
                fallback: |_| rsx! {
                    div { class: "page-wrap py-16",
                        p { class: "empty-state-panel zh", "加载中…" }
                    }
                },
                Outlet::<Route> {}
            }
        }
        Footer {}
    }
}

#[component]
fn Nav(current: Option<Route>) -> Element {
    let is_home = matches!(&current, Some(Route::Home {}));
    let is_services = matches!(
        &current,
        Some(Route::Services {}) | Some(Route::ServicesDdp {}) | Some(Route::ServicesAcg {})
    );
    let is_console = matches!(
        &current,
        Some(Route::ConsoleHome {})
            | Some(Route::ConsoleAcg {})
            | Some(Route::ConsoleAcgUpstreams {})
            | Some(Route::ConsoleAcgConfigs {})
            | Some(Route::ConsoleDdp {})
            | Some(Route::ConsoleDdpResources {})
            | Some(Route::ConsoleDdpEvents {})
            | Some(Route::ConsoleDdpIncidents {})
    );
    let is_insights = matches!(
        &current,
        Some(Route::Insights {}) | Some(Route::Insight { .. })
    );
    let is_examples = matches!(
        &current,
        Some(Route::ComponentsShowcase {}) | Some(Route::ChartsShowcase {})
    );
    rsx! {
        nav { class: "border-b border-line",
            div { class: "page-wrap nav-inner",
                Link { to: Route::Home {}, class: "flex items-center no-underline text-inherit",
                    span { class: "font-mono text-10 tracking-wide uppercase font-medium", "INTUITIONLAB" }
                    span { class: "mark-line" }
                    span { class: "text-13 text-ink-secondary tracking-tight zh", "因途实验室" }
                }
                div { class: "flex gap-8",
                    Link {
                        to: Route::Home {},
                        class: if is_home { "nav-link current zh" } else { "nav-link zh" },
                        "首页"
                    }
                    Link {
                        to: Route::Services {},
                        class: if is_services { "nav-link current zh" } else { "nav-link zh" },
                        "服务"
                    }
                    Link {
                        to: Route::ConsoleHome {},
                        class: if is_console { "nav-link current zh" } else { "nav-link zh" },
                        "控制台"
                    }
                    Link {
                        to: Route::Insights {},
                        class: if is_insights { "nav-link current zh" } else { "nav-link zh" },
                        "洞察"
                    }
                    Link {
                        to: Route::ComponentsShowcase {},
                        class: if is_examples { "nav-link current zh" } else { "nav-link zh" },
                        "示例"
                    }
                    a { href: "mailto:contact@intuitionlab.space", class: "nav-link zh", "联系" }
                }
            }
        }
    }
}

#[component]
fn Footer() -> Element {
    rsx! {
        footer {
            div { class: "page-wrap flex items-baseline justify-between py-10",
                a {
                    href: "mailto:contact@intuitionlab.space",
                    class: "contact-link font-mono text-12 text-ink-tertiary",
                    "contact@intuitionlab.space"
                }
                span { class: "font-mono text-10 text-ink-faint", "© 2026 因途实验室" }
            }
        }
    }
}
