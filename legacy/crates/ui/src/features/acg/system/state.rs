use dioxus::prelude::*;

#[derive(Clone, Copy)]
pub struct AcgSystemStore {
    configs: Signal<Vec<intuitionlab_api::AcgConfigDto>>,
    upstreams: Signal<Vec<intuitionlab_api::AcgUpstreamTargetDto>>,
}

impl AcgSystemStore {
    pub fn new(
        configs: Vec<intuitionlab_api::AcgConfigDto>,
        upstreams: Vec<intuitionlab_api::AcgUpstreamTargetDto>,
    ) -> Self {
        Self {
            configs: Signal::new(configs),
            upstreams: Signal::new(upstreams),
        }
    }

    pub fn configs(self) -> Signal<Vec<intuitionlab_api::AcgConfigDto>> {
        self.configs
    }

    pub fn upstreams(self) -> Signal<Vec<intuitionlab_api::AcgUpstreamTargetDto>> {
        self.upstreams
    }

    pub fn append_config(mut self, item: intuitionlab_api::AcgConfigDto) {
        self.configs.write().push(item);
    }

    pub fn replace_config(mut self, item: intuitionlab_api::AcgConfigDto) {
        if let Some(existing) = self
            .configs
            .write()
            .iter_mut()
            .find(|existing| existing.id == item.id)
        {
            *existing = item;
        }
    }

    pub fn remove_config(mut self, id: &str) {
        self.configs.write().retain(|item| item.id != id);
    }

    pub fn append_upstream(mut self, item: intuitionlab_api::AcgUpstreamTargetDto) {
        self.upstreams.write().push(item);
    }

    pub fn replace_upstream(mut self, item: intuitionlab_api::AcgUpstreamTargetDto) {
        if let Some(existing) = self
            .upstreams
            .write()
            .iter_mut()
            .find(|existing| existing.id == item.id)
        {
            *existing = item;
        }
    }

    pub fn remove_upstream(mut self, id: &str) {
        self.upstreams.write().retain(|item| item.id != id);
    }
}

pub fn use_acg_system_store() -> AcgSystemStore {
    use_context::<AcgSystemStore>()
}

pub fn use_acg_configs() -> Result<Signal<Vec<intuitionlab_api::AcgConfigDto>>, RenderError> {
    Ok(use_acg_system_store().configs())
}

pub fn use_acg_upstream_targets(
) -> Result<Signal<Vec<intuitionlab_api::AcgUpstreamTargetDto>>, RenderError> {
    Ok(use_acg_system_store().upstreams())
}
