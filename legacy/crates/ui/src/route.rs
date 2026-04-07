use dioxus::prelude::*;

use crate::features::{acg::AcgSystemLayout, ddp::DdpSystemLayout};
use crate::layout::SiteLayout;
use crate::pages::examples::{ChartsShowcase, ComponentsShowcase};
use crate::pages::{
    ConsoleAcg, ConsoleAcgConfigs, ConsoleAcgUpstreams, ConsoleDdp, ConsoleDdpEvents,
    ConsoleDdpIncidents, ConsoleDdpResources, ConsoleHome, Home, Insight, Insights, Services,
    ServicesAcg, ServicesDdp,
};

#[derive(Clone, Debug, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
    #[layout(SiteLayout)]
        #[route("/")]
        Home {},
        #[route("/services")]
        Services {},
        #[route("/services/ddp")]
        ServicesDdp {},
        #[route("/services/acg")]
        ServicesAcg {},
        #[route("/console")]
        ConsoleHome {},
        #[nest("/console/acg")]
            #[layout(AcgSystemLayout)]
                #[route("/")]
                ConsoleAcg {},
                #[route("/upstreams")]
                ConsoleAcgUpstreams {},
                #[route("/configs")]
                ConsoleAcgConfigs {},
            #[end_layout]
        #[end_nest]
        #[nest("/console/ddp")]
            #[layout(DdpSystemLayout)]
                #[route("/")]
                ConsoleDdp {},
                #[route("/resources")]
                ConsoleDdpResources {},
                #[route("/events")]
                ConsoleDdpEvents {},
                #[route("/incidents")]
                ConsoleDdpIncidents {},
            #[end_layout]
        #[end_nest]
        #[route("/insights")]
        Insights {},
        #[route("/insights/:id")]
        Insight { id: String },
        #[route("/examples/components")]
        ComponentsShowcase {},
        #[route("/examples/charts")]
        ChartsShowcase {},
}
