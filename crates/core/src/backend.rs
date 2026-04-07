use crate::{
    create_acg_config, create_acg_upstream_target, create_ddp_event, create_ddp_incident,
    create_ddp_resource, delete_acg_config, delete_acg_upstream_target, delete_ddp_event,
    delete_ddp_incident, delete_ddp_resource, get_acg_config, get_acg_config_view,
    get_acg_upstream_target, get_insight, list_acg_config_views, list_acg_configs,
    list_acg_upstream_targets, list_ddp_events, list_ddp_incidents, list_ddp_resources,
    list_insights, transition_acg_config_status, update_acg_config, update_acg_upstream_target,
    AcgConfig, AcgConfigView, AcgEntryStatus, AcgUpstreamTarget, AppError, AppState, BackendConfig,
    DdpEvent, DdpIncident, DdpResource, InsightDetail, InsightPreview, NewAcgConfig,
    NewAcgUpstreamTarget, NewDdpEvent, NewDdpIncident, NewDdpResource, UpdateAcgConfig,
    UpdateAcgUpstreamTarget,
};

/// The runtime root object for the application backend.
///
/// It owns the initialized backend configuration and state. Adapter layers such as
/// HTTP serving and FFI should work from this type instead of reconstructing their
/// own view of the backend.
#[derive(Clone)]
pub struct AppBackend {
    config: BackendConfig,
    state: AppState,
}

impl AppBackend {
    /// Boot a backend instance from the provided configuration.
    pub async fn boot(config: BackendConfig) -> Result<Self, AppError> {
        let state = crate::runtime::bootstrap_app_state(&config).await?;
        Ok(Self { config, state })
    }

    /// Access the immutable runtime configuration for this backend instance.
    pub fn config(&self) -> &BackendConfig {
        &self.config
    }

    /// Borrow the initialized application state.
    pub fn state(&self) -> &AppState {
        &self.state
    }

    /// Clone the application state for use in adapter layers that need ownership.
    pub fn clone_state(&self) -> AppState {
        self.state.clone()
    }

    /// Run the list-insights use case against this backend instance.
    pub async fn list_insights(&self) -> Result<Vec<InsightPreview>, AppError> {
        list_insights(&self.state).await
    }

    /// Run the get-insight use case against this backend instance.
    pub async fn get_insight(&self, id: &str) -> Result<Option<InsightDetail>, AppError> {
        get_insight(&self.state, id).await
    }

    pub async fn get_concept_graph(&self) -> Result<crate::ConceptGraph, AppError> {
        crate::get_concept_graph(&self.state).await
    }

    /// List configured application control gateway entries from this backend instance.
    pub async fn list_acg_configs(&self) -> Result<Vec<AcgConfig>, AppError> {
        list_acg_configs(&self.state).await
    }

    /// List assembled ACG config views from this backend instance.
    pub async fn list_acg_config_views(&self) -> Result<Vec<AcgConfigView>, AppError> {
        list_acg_config_views(&self.state).await
    }

    /// List configured ACG upstream targets from this backend instance.
    pub async fn list_acg_upstream_targets(&self) -> Result<Vec<AcgUpstreamTarget>, AppError> {
        list_acg_upstream_targets(&self.state).await
    }

    /// Read a single application control gateway config from this backend instance.
    pub async fn get_acg_config(&self, id: &str) -> Result<Option<AcgConfig>, AppError> {
        get_acg_config(&self.state, id).await
    }

    /// Read a single assembled ACG config view from this backend instance.
    pub async fn get_acg_config_view(&self, id: &str) -> Result<Option<AcgConfigView>, AppError> {
        get_acg_config_view(&self.state, id).await
    }

    /// Read a single ACG upstream target from this backend instance.
    pub async fn get_acg_upstream_target(
        &self,
        id: &str,
    ) -> Result<Option<AcgUpstreamTarget>, AppError> {
        get_acg_upstream_target(&self.state, id).await
    }

    /// Create an application control gateway config in this backend instance.
    pub async fn create_acg_config(&self, input: NewAcgConfig) -> Result<AcgConfig, AppError> {
        create_acg_config(&self.state, input).await
    }

    /// Create an ACG upstream target in this backend instance.
    pub async fn create_acg_upstream_target(
        &self,
        input: NewAcgUpstreamTarget,
    ) -> Result<AcgUpstreamTarget, AppError> {
        create_acg_upstream_target(&self.state, input).await
    }

    /// Update an existing application control gateway config in this backend instance.
    pub async fn update_acg_config(
        &self,
        id: &str,
        input: UpdateAcgConfig,
    ) -> Result<AcgConfig, AppError> {
        update_acg_config(&self.state, id, input).await
    }

    /// Update an existing ACG upstream target in this backend instance.
    pub async fn update_acg_upstream_target(
        &self,
        id: &str,
        input: UpdateAcgUpstreamTarget,
    ) -> Result<AcgUpstreamTarget, AppError> {
        update_acg_upstream_target(&self.state, id, input).await
    }

    pub async fn delete_acg_config(&self, id: &str) -> Result<(), AppError> {
        delete_acg_config(&self.state, id).await
    }

    pub async fn delete_acg_upstream_target(&self, id: &str) -> Result<(), AppError> {
        delete_acg_upstream_target(&self.state, id).await
    }

    pub async fn transition_acg_config_status(
        &self,
        id: &str,
        target_status: AcgEntryStatus,
    ) -> Result<AcgConfig, AppError> {
        transition_acg_config_status(&self.state, id, target_status).await
    }

    /// List DDP resources from this backend instance.
    pub async fn list_ddp_resources(&self) -> Result<Vec<DdpResource>, AppError> {
        list_ddp_resources(&self.state).await
    }

    pub async fn list_ddp_events(&self) -> Result<Vec<DdpEvent>, AppError> {
        list_ddp_events(&self.state).await
    }

    pub async fn list_ddp_incidents(&self) -> Result<Vec<DdpIncident>, AppError> {
        list_ddp_incidents(&self.state).await
    }

    /// Create a DDP resource in this backend instance.
    pub async fn create_ddp_resource(
        &self,
        input: NewDdpResource,
    ) -> Result<DdpResource, AppError> {
        create_ddp_resource(&self.state, input).await
    }

    pub async fn create_ddp_event(&self, input: NewDdpEvent) -> Result<DdpEvent, AppError> {
        create_ddp_event(&self.state, input).await
    }

    pub async fn create_ddp_incident(
        &self,
        input: NewDdpIncident,
    ) -> Result<DdpIncident, AppError> {
        create_ddp_incident(&self.state, input).await
    }

    pub async fn delete_ddp_resource(&self, id: &str) -> Result<(), AppError> {
        delete_ddp_resource(&self.state, id).await
    }

    pub async fn delete_ddp_event(&self, id: &str) -> Result<(), AppError> {
        delete_ddp_event(&self.state, id).await
    }

    pub async fn delete_ddp_incident(&self, id: &str) -> Result<(), AppError> {
        delete_ddp_incident(&self.state, id).await
    }
}
