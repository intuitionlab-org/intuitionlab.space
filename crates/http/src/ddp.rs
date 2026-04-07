use crate::collection::{build_collection_response, collection_query_from_parts, is_descending};
use crate::error::HttpResult;
use crate::state::HttpState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use intuitionlab_api::parsing::{
    normalize_ddp_event_list_query, normalize_ddp_incident_list_query,
    normalize_ddp_resource_list_query, parse_ddp_attack_phase, parse_ddp_deployment_zone,
    parse_ddp_event_status, parse_ddp_incident_status, parse_ddp_incident_verdict,
    parse_ddp_risk_level, parse_ddp_status,
};
use intuitionlab_api::{
    CollectionSummaryDto, CreateDdpEventRequestDto, CreateDdpIncidentRequestDto,
    CreateDdpResourceRequestDto, DdpEventCollectionDto, DdpEventDto, DdpEventListQueryDto,
    DdpIncidentCollectionDto, DdpIncidentDto, DdpIncidentListQueryDto, DdpResourceCollectionDto,
    DdpResourceDto, DdpResourceListQueryDto,
};
use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
pub(crate) struct RawDdpResourceListQuery {
    page: Option<u32>,
    per_page: Option<u32>,
    sort_by: Option<String>,
    sort_dir: Option<String>,
    protocol: Option<String>,
    deployment_zone: Option<String>,
    status: Option<String>,
    tag: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub(crate) struct RawDdpEventListQuery {
    page: Option<u32>,
    per_page: Option<u32>,
    sort_by: Option<String>,
    sort_dir: Option<String>,
    attack_phase: Option<String>,
    risk_level: Option<String>,
    status: Option<String>,
    asset_entry_slug: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub(crate) struct RawDdpIncidentListQuery {
    page: Option<u32>,
    per_page: Option<u32>,
    sort_by: Option<String>,
    sort_dir: Option<String>,
    status: Option<String>,
    verdict: Option<String>,
    event_id: Option<String>,
}

pub async fn create_ddp_resource(
    State(state): State<HttpState>,
    Json(input): Json<CreateDdpResourceRequestDto>,
) -> HttpResult<Json<DdpResourceDto>> {
    let deployment_zone = parse_ddp_deployment_zone(&input.deployment_zone)?;
    let status = input.status.as_deref().map(parse_ddp_status).transpose()?;
    let resource = state
        .backend
        .create_ddp_resource(intuitionlab_core::NewDdpResource {
            name: input.name,
            protocol: input.protocol,
            entry_slug: input.entry_slug,
            response_profile: input.response_profile,
            deployment_zone,
            status,
            tags: input.tags,
        })
        .await?;
    Ok(Json(resource.into()))
}

pub async fn create_ddp_event(
    State(state): State<HttpState>,
    Json(input): Json<CreateDdpEventRequestDto>,
) -> HttpResult<Json<DdpEventDto>> {
    let attack_phase = parse_ddp_attack_phase(&input.attack_phase)?;
    let risk_level = parse_ddp_risk_level(&input.risk_level)?;
    let status = parse_ddp_event_status(&input.status)?;
    let event = state
        .backend
        .create_ddp_event(intuitionlab_core::NewDdpEvent {
            asset_entry_slug: input.asset_entry_slug,
            title: input.title,
            source_ip: input.source_ip,
            attack_phase,
            risk_level,
            status,
            summary: input.summary,
        })
        .await?;
    Ok(Json(event.into()))
}

pub async fn create_ddp_incident(
    State(state): State<HttpState>,
    Json(input): Json<CreateDdpIncidentRequestDto>,
) -> HttpResult<Json<DdpIncidentDto>> {
    let status = parse_ddp_incident_status(&input.status)?;
    let verdict = parse_ddp_incident_verdict(&input.verdict)?;
    let incident = state
        .backend
        .create_ddp_incident(intuitionlab_core::NewDdpIncident {
            event_id: input.event_id,
            title: input.title,
            status,
            verdict,
            summary: input.summary,
        })
        .await?;
    Ok(Json(incident.into()))
}

pub async fn list_ddp_resources(
    State(state): State<HttpState>,
    Query(raw): Query<RawDdpResourceListQuery>,
) -> HttpResult<Json<DdpResourceCollectionDto>> {
    let query = normalize_ddp_resource_list_query(DdpResourceListQueryDto {
        collection: collection_query_from_parts(raw.page, raw.per_page, raw.sort_by, raw.sort_dir),
        protocol: raw.protocol,
        deployment_zone: raw.deployment_zone,
        status: raw.status,
        tag: raw.tag,
    })?;
    let collection = query.collection.clone();
    let mut items: Vec<DdpResourceDto> = state
        .backend
        .list_ddp_resources()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    if let Some(protocol) = query.protocol.as_deref() {
        items.retain(|item| item.protocol == protocol);
    }
    if let Some(deployment_zone) = query.deployment_zone.as_deref() {
        items.retain(|item| item.deployment_zone == deployment_zone);
    }
    if let Some(status) = query.status.as_deref() {
        items.retain(|item| item.status == status);
    }
    if let Some(tag) = query.tag.as_deref() {
        items.retain(|item| item.tags.iter().any(|candidate| candidate == tag));
    }
    sort_ddp_resources(
        &mut items,
        query.collection.sort_by.as_deref(),
        is_descending(&collection),
    );
    let summary = Some(CollectionSummaryDto { total: items.len() });
    Ok(Json(build_collection_response(
        items,
        query,
        &collection,
        summary,
    )))
}

pub async fn list_ddp_events(
    State(state): State<HttpState>,
    Query(raw): Query<RawDdpEventListQuery>,
) -> HttpResult<Json<DdpEventCollectionDto>> {
    let query = normalize_ddp_event_list_query(DdpEventListQueryDto {
        collection: collection_query_from_parts(raw.page, raw.per_page, raw.sort_by, raw.sort_dir),
        attack_phase: raw.attack_phase,
        risk_level: raw.risk_level,
        status: raw.status,
        asset_entry_slug: raw.asset_entry_slug,
    })?;
    let collection = query.collection.clone();
    let mut items: Vec<DdpEventDto> = state
        .backend
        .list_ddp_events()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    if let Some(attack_phase) = query.attack_phase.as_deref() {
        items.retain(|item| item.attack_phase == attack_phase);
    }
    if let Some(risk_level) = query.risk_level.as_deref() {
        items.retain(|item| item.risk_level == risk_level);
    }
    if let Some(status) = query.status.as_deref() {
        items.retain(|item| item.status == status);
    }
    if let Some(asset_entry_slug) = query.asset_entry_slug.as_deref() {
        items.retain(|item| item.asset_entry_slug == asset_entry_slug);
    }
    sort_ddp_events(
        &mut items,
        query.collection.sort_by.as_deref(),
        is_descending(&collection),
    );
    let summary = Some(CollectionSummaryDto { total: items.len() });
    Ok(Json(build_collection_response(
        items,
        query,
        &collection,
        summary,
    )))
}

pub async fn list_ddp_incidents(
    State(state): State<HttpState>,
    Query(raw): Query<RawDdpIncidentListQuery>,
) -> HttpResult<Json<DdpIncidentCollectionDto>> {
    let query = normalize_ddp_incident_list_query(DdpIncidentListQueryDto {
        collection: collection_query_from_parts(raw.page, raw.per_page, raw.sort_by, raw.sort_dir),
        status: raw.status,
        verdict: raw.verdict,
        event_id: raw.event_id,
    })?;
    let collection = query.collection.clone();
    let mut items: Vec<DdpIncidentDto> = state
        .backend
        .list_ddp_incidents()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    if let Some(status) = query.status.as_deref() {
        items.retain(|item| item.status == status);
    }
    if let Some(verdict) = query.verdict.as_deref() {
        items.retain(|item| item.verdict == verdict);
    }
    if let Some(event_id) = query.event_id.as_deref() {
        items.retain(|item| item.event_id == event_id);
    }
    sort_ddp_incidents(
        &mut items,
        query.collection.sort_by.as_deref(),
        is_descending(&collection),
    );
    let summary = Some(CollectionSummaryDto { total: items.len() });
    Ok(Json(build_collection_response(
        items,
        query,
        &collection,
        summary,
    )))
}

pub async fn delete_ddp_resource(
    State(state): State<HttpState>,
    Path(id): Path<String>,
) -> HttpResult<StatusCode> {
    state.backend.delete_ddp_resource(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_ddp_event(
    State(state): State<HttpState>,
    Path(id): Path<String>,
) -> HttpResult<StatusCode> {
    state.backend.delete_ddp_event(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_ddp_incident(
    State(state): State<HttpState>,
    Path(id): Path<String>,
) -> HttpResult<StatusCode> {
    state.backend.delete_ddp_incident(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn sort_ddp_resources(items: &mut [DdpResourceDto], sort_by: Option<&str>, descending: bool) {
    match sort_by {
        Some("name") => items.sort_by(|left, right| left.name.cmp(&right.name)),
        Some("protocol") => items.sort_by(|left, right| left.protocol.cmp(&right.protocol)),
        Some("deployment_zone") => {
            items.sort_by(|left, right| left.deployment_zone.cmp(&right.deployment_zone))
        }
        Some("status") => items.sort_by(|left, right| left.status.cmp(&right.status)),
        Some("created_at") => items.sort_by(|left, right| left.created_at.cmp(&right.created_at)),
        _ => {}
    }
    if descending {
        items.reverse();
    }
}

fn sort_ddp_events(items: &mut [DdpEventDto], sort_by: Option<&str>, descending: bool) {
    match sort_by {
        Some("title") => items.sort_by(|left, right| left.title.cmp(&right.title)),
        Some("attack_phase") => {
            items.sort_by(|left, right| left.attack_phase.cmp(&right.attack_phase))
        }
        Some("risk_level") => items.sort_by(|left, right| left.risk_level.cmp(&right.risk_level)),
        Some("status") => items.sort_by(|left, right| left.status.cmp(&right.status)),
        Some("observed_at") => {
            items.sort_by(|left, right| left.observed_at.cmp(&right.observed_at))
        }
        _ => {}
    }
    if descending {
        items.reverse();
    }
}

fn sort_ddp_incidents(items: &mut [DdpIncidentDto], sort_by: Option<&str>, descending: bool) {
    match sort_by {
        Some("title") => items.sort_by(|left, right| left.title.cmp(&right.title)),
        Some("status") => items.sort_by(|left, right| left.status.cmp(&right.status)),
        Some("verdict") => items.sort_by(|left, right| left.verdict.cmp(&right.verdict)),
        Some("created_at") => items.sort_by(|left, right| left.created_at.cmp(&right.created_at)),
        _ => {}
    }
    if descending {
        items.reverse();
    }
}
