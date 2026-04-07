use crate::features::acg::system::state::AcgSystemStore;
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn AcgSystemLayout() -> Element {
    let configs = use_loader(move || intuitionlab_api::list_acg_configs())?;
    let upstreams = use_loader(move || intuitionlab_api::list_acg_upstream_targets())?;
    use_context_provider(|| AcgSystemStore::new(configs.read().clone(), upstreams.read().clone()));

    rsx! { Outlet::<Route> {} }
}
