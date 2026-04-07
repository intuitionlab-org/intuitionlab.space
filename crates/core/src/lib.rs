//! Backend core for the IntuitionLab workspace.
//!
//! This crate owns the domain model, backend runtime root object, storage access,
//! and backend-facing use cases. It should not depend on UI, HTTP, or FFI layers.

pub mod backend;
pub mod config;
pub mod db;
pub mod entity;
pub mod error;
pub mod etl;
pub mod runtime;
pub mod service;
pub mod state;
pub mod tracing;

pub use backend::AppBackend;
pub use config::BackendConfig;
pub use db::{create_surreal, duckdb_types, run_duckdb_blocking, DuckDb, SurrealDb};
pub use entity::{
    AcgConfig, AcgConfigView, AcgEntryStatus, AcgEnvironment, AcgPathMode, AcgUpstreamTarget,
    AcgUpstreamZone, ConceptGraph, ConceptGraphEdge, ConceptGraphNode, DdpAssetStatus,
    DdpAttackPhase, DdpDeploymentZone, DdpEvent, DdpEventStatus, DdpIncident,
    DdpIncidentStatus, DdpIncidentVerdict, DdpResource, DdpRiskLevel, InsightDetail,
    InsightPreview, LabInfo, NewAcgConfig, NewAcgUpstreamTarget, NewDdpEvent, NewDdpIncident,
    NewDdpResource, UpdateAcgConfig, UpdateAcgUpstreamTarget,
};
pub use error::AppError;
pub use runtime::bootstrap_app_state;
pub use service::{
    create_acg_config, create_acg_upstream_target, create_ddp_event, create_ddp_incident,
    create_ddp_resource, delete_acg_config, delete_acg_upstream_target, delete_ddp_event,
    delete_ddp_incident, delete_ddp_resource, get_acg_config, get_acg_config_view,
    get_acg_upstream_target, get_concept_graph, get_insight, list_acg_config_views,
    list_acg_configs, list_acg_upstream_targets, list_ddp_events, list_ddp_incidents,
    list_ddp_resources, list_insights, transition_acg_config_status, update_acg_config,
    update_acg_upstream_target,
};
pub use state::AppState;
pub use tracing::init_tracing;
