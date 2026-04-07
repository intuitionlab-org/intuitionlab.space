pub const HEALTH: &str = "/api/health";
pub const PLATFORM_SUMMARY: &str = "/api/platform/summary";
pub const INSIGHTS: &str = "/api/insights";
pub const INSIGHT_DETAIL: &str = "/api/insights/{id}";
pub const EXAMPLE_CHART: &str = "/api/examples/chart-option";
pub const CONCEPT_GRAPH: &str = "/api/concepts/graph";

pub mod acg {
    pub const CONFIGS: &str = "/api/acg/configs";
    pub const CONFIG_DETAIL: &str = "/api/acg/configs/{id}";
    pub const CONFIG_STATUS: &str = "/api/acg/configs/{id}/status";
    pub const UPSTREAMS: &str = "/api/acg/upstreams";
    pub const UPSTREAM_DETAIL: &str = "/api/acg/upstreams/{id}";
}

pub mod ddp {
    pub const RESOURCES: &str = "/api/ddp/resources";
    pub const RESOURCE_DETAIL: &str = "/api/ddp/resources/{id}";
    pub const EVENTS: &str = "/api/ddp/events";
    pub const EVENT_DETAIL: &str = "/api/ddp/events/{id}";
    pub const INCIDENTS: &str = "/api/ddp/incidents";
    pub const INCIDENT_DETAIL: &str = "/api/ddp/incidents/{id}";
}
