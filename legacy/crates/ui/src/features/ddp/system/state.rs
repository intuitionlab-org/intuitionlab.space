use dioxus::prelude::*;

#[derive(Clone, Copy)]
pub struct DdpSystemStore {
    resources: Signal<Vec<intuitionlab_api::DdpResourceDto>>,
    events: Signal<Vec<intuitionlab_api::DdpEventDto>>,
    incidents: Signal<Vec<intuitionlab_api::DdpIncidentDto>>,
}

impl DdpSystemStore {
    pub fn new(
        resources: Vec<intuitionlab_api::DdpResourceDto>,
        events: Vec<intuitionlab_api::DdpEventDto>,
        incidents: Vec<intuitionlab_api::DdpIncidentDto>,
    ) -> Self {
        Self {
            resources: Signal::new(resources),
            events: Signal::new(events),
            incidents: Signal::new(incidents),
        }
    }

    pub fn resources(self) -> Signal<Vec<intuitionlab_api::DdpResourceDto>> {
        self.resources
    }

    pub fn events(self) -> Signal<Vec<intuitionlab_api::DdpEventDto>> {
        self.events
    }

    pub fn incidents(self) -> Signal<Vec<intuitionlab_api::DdpIncidentDto>> {
        self.incidents
    }

    pub fn append_resource(mut self, item: intuitionlab_api::DdpResourceDto) {
        self.resources.write().push(item);
    }

    pub fn remove_resource(mut self, id: &str) {
        self.resources.write().retain(|item| item.id != id);
    }

    pub fn append_event(mut self, item: intuitionlab_api::DdpEventDto) {
        self.events.write().push(item);
    }

    pub fn remove_event(mut self, id: &str) {
        self.events.write().retain(|item| item.id != id);
    }

    pub fn append_incident(mut self, item: intuitionlab_api::DdpIncidentDto) {
        self.incidents.write().push(item);
    }

    pub fn remove_incident(mut self, id: &str) {
        self.incidents.write().retain(|item| item.id != id);
    }
}

pub fn use_ddp_system_store() -> DdpSystemStore {
    use_context::<DdpSystemStore>()
}

pub fn use_ddp_resources() -> Result<Signal<Vec<intuitionlab_api::DdpResourceDto>>, RenderError> {
    Ok(use_ddp_system_store().resources())
}

pub fn use_ddp_events() -> Result<Signal<Vec<intuitionlab_api::DdpEventDto>>, RenderError> {
    Ok(use_ddp_system_store().events())
}

pub fn use_ddp_incidents() -> Result<Signal<Vec<intuitionlab_api::DdpIncidentDto>>, RenderError> {
    Ok(use_ddp_system_store().incidents())
}
