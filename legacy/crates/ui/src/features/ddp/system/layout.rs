use crate::features::ddp::system::state::DdpSystemStore;
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn DdpSystemLayout() -> Element {
    let resources = use_loader(move || intuitionlab_api::list_ddp_resources())?;
    let events = use_loader(move || intuitionlab_api::list_ddp_events())?;
    let incidents = use_loader(move || intuitionlab_api::list_ddp_incidents())?;
    use_context_provider(|| {
        DdpSystemStore::new(
            resources.read().clone(),
            events.read().clone(),
            incidents.read().clone(),
        )
    });

    rsx! { Outlet::<Route> {} }
}
