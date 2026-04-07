use dioxus::prelude::*;

#[used]
static STYLES_DIR: Asset = asset!("/assets/styles", AssetOptions::folder());

const DX_SITE_CSS: Asset = asset!("/assets/site.css");

#[component]
pub fn App() -> Element {
    let stylesheet_href = if std::env::var_os("DIOXUS_CLI_ENABLED").is_some() {
        DX_SITE_CSS.to_string()
    } else {
        "/assets/site.css".to_string()
    };

    rsx! {
        document::Link {
            rel: "preconnect",
            href: "https://fonts.googleapis.com",
        }
        document::Link {
            rel: "preconnect",
            href: "https://fonts.gstatic.com",
            crossorigin: "anonymous",
        }
        document::Link {
            rel: "stylesheet",
            href: "https://fonts.googleapis.com/css2?family=Inter:wght@200;300;400;500&family=JetBrains+Mono:wght@400;500&family=Noto+Sans+SC:wght@200;300;400;500&display=swap",
        }
        document::Stylesheet { href: stylesheet_href }
        div {
            class: "page-body",
            Router::<crate::Route> {}
        }
    }
}
