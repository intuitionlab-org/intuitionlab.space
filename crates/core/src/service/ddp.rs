use crate::service::util::{now_timestamp_string, slugify};
use crate::{
    AppError, AppState, DdpAssetStatus, DdpDeploymentZone, DdpEvent, DdpIncident, DdpResource,
    NewDdpEvent, NewDdpIncident, NewDdpResource,
};
use std::collections::HashMap;

pub async fn list_ddp_resources(state: &AppState) -> Result<Vec<DdpResource>, AppError> {
    let resources = state
        .ddp_resources
        .read()
        .map_err(|_| AppError::Config("ddp resource store poisoned".into()))?;

    let mut values = resources.values().cloned().collect::<Vec<_>>();
    values.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    Ok(values)
}

pub async fn list_ddp_events(state: &AppState) -> Result<Vec<DdpEvent>, AppError> {
    let events = state
        .ddp_events
        .read()
        .map_err(|_| AppError::Config("ddp event store poisoned".into()))?;

    let mut values = events.values().cloned().collect::<Vec<_>>();
    values.sort_by(|a, b| a.observed_at.cmp(&b.observed_at));
    Ok(values)
}

pub async fn list_ddp_incidents(state: &AppState) -> Result<Vec<DdpIncident>, AppError> {
    let incidents = state
        .ddp_incidents
        .read()
        .map_err(|_| AppError::Config("ddp incident store poisoned".into()))?;

    let mut values = incidents.values().cloned().collect::<Vec<_>>();
    values.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    Ok(values)
}

pub async fn create_ddp_resource(
    state: &AppState,
    input: NewDdpResource,
) -> Result<DdpResource, AppError> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation("resource name is empty".into()));
    }

    let protocol = input.protocol.trim().to_ascii_lowercase();
    if protocol.is_empty() {
        return Err(AppError::Validation("protocol is empty".into()));
    }
    if !matches!(protocol.as_str(), "http" | "ssh" | "smb") {
        return Err(AppError::Validation(format!(
            "unsupported protocol `{protocol}`"
        )));
    }

    let response_profile = input.response_profile.trim().to_string();
    if response_profile.is_empty() {
        return Err(AppError::Validation("response profile is empty".into()));
    }

    let preferred_slug = slugify(if input.entry_slug.trim().is_empty() {
        &name
    } else {
        input.entry_slug.trim()
    });
    if preferred_slug.is_empty() {
        return Err(AppError::Validation("resource entry slug is empty".into()));
    }

    let mut resources = state
        .ddp_resources
        .write()
        .map_err(|_| AppError::Config("ddp resource store poisoned".into()))?;

    let entry_slug = unique_ddp_resource_slug(&resources, &preferred_slug, input.deployment_zone);
    let created_at = now_timestamp_string();
    let status = input.status.unwrap_or(DdpAssetStatus::Draft);

    let resource = DdpResource {
        id: entry_slug.clone(),
        name,
        protocol,
        entry_slug: entry_slug.clone(),
        response_profile,
        deployment_zone: input.deployment_zone,
        status,
        tags: sanitize_tags(input.tags),
        created_at,
    };

    resources.insert(entry_slug, resource.clone());

    Ok(resource)
}

pub async fn create_ddp_event(state: &AppState, input: NewDdpEvent) -> Result<DdpEvent, AppError> {
    let asset_entry_slug = input.asset_entry_slug.trim().to_string();
    if asset_entry_slug.is_empty() {
        return Err(AppError::Validation(
            "event asset_entry_slug is empty".into(),
        ));
    }

    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::Validation("event title is empty".into()));
    }

    let source_ip = input.source_ip.trim().to_string();
    if source_ip.is_empty() {
        return Err(AppError::Validation("event source_ip is empty".into()));
    }

    let summary = input.summary.trim().to_string();
    if summary.is_empty() {
        return Err(AppError::Validation("event summary is empty".into()));
    }

    let resources = state
        .ddp_resources
        .read()
        .map_err(|_| AppError::Config("ddp resource store poisoned".into()))?;

    if !resources
        .values()
        .any(|item| item.entry_slug == asset_entry_slug)
    {
        return Err(AppError::Validation(format!(
            "ddp event references unknown asset `{asset_entry_slug}`"
        )));
    }
    drop(resources);

    let mut events = state
        .ddp_events
        .write()
        .map_err(|_| AppError::Config("ddp event store poisoned".into()))?;

    let observed_at = now_timestamp_string();
    let id = format!("{asset_entry_slug}-{observed_at}");

    let event = DdpEvent {
        id: id.clone(),
        asset_entry_slug,
        title,
        source_ip,
        attack_phase: input.attack_phase,
        risk_level: input.risk_level,
        status: input.status,
        summary,
        observed_at,
    };

    events.insert(id, event.clone());
    Ok(event)
}

pub async fn create_ddp_incident(
    state: &AppState,
    input: NewDdpIncident,
) -> Result<DdpIncident, AppError> {
    let event_id = input.event_id.trim().to_string();
    if event_id.is_empty() {
        return Err(AppError::Validation("incident event_id is empty".into()));
    }

    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::Validation("incident title is empty".into()));
    }

    let summary = input.summary.trim().to_string();
    if summary.is_empty() {
        return Err(AppError::Validation("incident summary is empty".into()));
    }

    let events = state
        .ddp_events
        .read()
        .map_err(|_| AppError::Config("ddp event store poisoned".into()))?;

    let related_event = events.get(&event_id).cloned().ok_or_else(|| {
        AppError::Validation(format!(
            "ddp incident references unknown event `{event_id}`"
        ))
    })?;
    drop(events);

    let mut incidents = state
        .ddp_incidents
        .write()
        .map_err(|_| AppError::Config("ddp incident store poisoned".into()))?;

    let created_at = now_timestamp_string();
    let id = format!("incident-{created_at}");

    let incident = DdpIncident {
        id: id.clone(),
        event_id,
        asset_entry_slug: related_event.asset_entry_slug,
        title,
        status: input.status,
        verdict: input.verdict,
        summary,
        created_at,
    };

    incidents.insert(id, incident.clone());
    Ok(incident)
}

pub async fn delete_ddp_resource(state: &AppState, id: &str) -> Result<(), AppError> {
    let mut resources = state
        .ddp_resources
        .write()
        .map_err(|_| AppError::Config("ddp resource store poisoned".into()))?;

    if resources.remove(id).is_some() {
        Ok(())
    } else {
        Err(AppError::NotFound(format!("resource `{id}` not found")))
    }
}

pub async fn delete_ddp_event(state: &AppState, id: &str) -> Result<(), AppError> {
    let mut events = state
        .ddp_events
        .write()
        .map_err(|_| AppError::Config("ddp event store poisoned".into()))?;

    if events.remove(id).is_some() {
        Ok(())
    } else {
        Err(AppError::NotFound(format!("ddp event `{id}` not found")))
    }
}

pub async fn delete_ddp_incident(state: &AppState, id: &str) -> Result<(), AppError> {
    let mut incidents = state
        .ddp_incidents
        .write()
        .map_err(|_| AppError::Config("ddp incident store poisoned".into()))?;

    if incidents.remove(id).is_some() {
        Ok(())
    } else {
        Err(AppError::NotFound(format!("ddp incident `{id}` not found")))
    }
}

fn unique_ddp_resource_slug(
    resources: &HashMap<String, DdpResource>,
    preferred_slug: &str,
    deployment_zone: DdpDeploymentZone,
) -> String {
    if !resource_slug_conflicts(resources, preferred_slug, deployment_zone) {
        return preferred_slug.to_string();
    }

    for idx in 2..10_000 {
        let candidate = format!("{preferred_slug}-{idx}");
        if !resource_slug_conflicts(resources, &candidate, deployment_zone) {
            return candidate;
        }
    }

    preferred_slug.to_string()
}

fn resource_slug_conflicts(
    resources: &HashMap<String, DdpResource>,
    entry_slug: &str,
    deployment_zone: DdpDeploymentZone,
) -> bool {
    resources
        .values()
        .any(|item| item.entry_slug == entry_slug && item.deployment_zone == deployment_zone)
}

fn sanitize_tags(tags: Vec<String>) -> Vec<String> {
    let mut values = tags
        .into_iter()
        .map(|tag| tag.trim().to_ascii_lowercase())
        .filter(|tag| !tag.is_empty())
        .collect::<Vec<_>>();
    values.sort();
    values.dedup();
    values
}
