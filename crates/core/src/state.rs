use crate::{AcgConfig, AcgUpstreamTarget, DdpEvent, DdpIncident, DdpResource, DuckDb};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Clone)]
pub struct AppState {
    pub(crate) duckdb: Option<Arc<DuckDb>>,
    pub(crate) acg_upstream_targets: Arc<RwLock<HashMap<String, AcgUpstreamTarget>>>,
    pub(crate) acg_configs: Arc<RwLock<HashMap<String, AcgConfig>>>,
    pub(crate) ddp_resources: Arc<RwLock<HashMap<String, DdpResource>>>,
    pub(crate) ddp_events: Arc<RwLock<HashMap<String, DdpEvent>>>,
    pub(crate) ddp_incidents: Arc<RwLock<HashMap<String, DdpIncident>>>,
}

impl AppState {
    pub(crate) fn new(
        duckdb: Option<Arc<DuckDb>>,
        acg_upstream_targets: Arc<RwLock<HashMap<String, AcgUpstreamTarget>>>,
        acg_configs: Arc<RwLock<HashMap<String, AcgConfig>>>,
        ddp_resources: Arc<RwLock<HashMap<String, DdpResource>>>,
        ddp_events: Arc<RwLock<HashMap<String, DdpEvent>>>,
        ddp_incidents: Arc<RwLock<HashMap<String, DdpIncident>>>,
    ) -> Self {
        Self {
            duckdb,
            acg_upstream_targets,
            acg_configs,
            ddp_resources,
            ddp_events,
            ddp_incidents,
        }
    }
}
