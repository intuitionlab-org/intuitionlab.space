use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn InsightRow(title: String, date: String, id: String) -> Element {
    rsx! {
        Link {
            to: Route::Insight { id: id.clone() },
            class: "insight-row flex justify-between items-baseline py-4 border-t border-line block no-underline text-inherit",
            span { class: "ins-title text-14 font-normal leading-[1.65] pr-10 zh", "{title}" }
            span { class: "font-mono text-11 text-ink-faint whitespace-nowrap tabular-nums", "{date}" }
        }
    }
}
