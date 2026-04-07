use crate::collection::{build_collection_response, collection_query_from_parts, is_descending};
use crate::error::HttpResult;
use crate::state::HttpState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use intuitionlab_api::parsing::{
    normalize_acg_config_list_query, normalize_acg_upstream_list_query, parse_acg_environment,
    parse_acg_path_mode, parse_acg_status, parse_acg_upstream_zone,
};
use intuitionlab_api::{
    AcgConfigCollectionDto, AcgConfigDto, AcgConfigListQueryDto, AcgUpstreamCollectionDto,
    AcgUpstreamListQueryDto, AcgUpstreamTargetDto, CollectionSummaryDto, CreateAcgConfigRequestDto,
    CreateAcgUpstreamTargetRequestDto, TransitionAcgConfigStatusRequestDto,
    UpdateAcgConfigRequestDto, UpdateAcgUpstreamTargetRequestDto,
};
use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
pub(crate) struct RawAcgConfigListQuery {
    page: Option<u32>,
    per_page: Option<u32>,
    sort_by: Option<String>,
    sort_dir: Option<String>,
    status: Option<String>,
    environment: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub(crate) struct RawAcgUpstreamListQuery {
    page: Option<u32>,
    per_page: Option<u32>,
    sort_by: Option<String>,
    sort_dir: Option<String>,
    zone: Option<String>,
}

pub async fn create_acg_config(
    State(state): State<HttpState>,
    Json(input): Json<CreateAcgConfigRequestDto>,
) -> HttpResult<Json<AcgConfigDto>> {
    let environment = parse_acg_environment(&input.environment)?;
    let path_mode = parse_acg_path_mode(&input.path_mode)?;
    let status = input.status.as_deref().map(parse_acg_status).transpose()?;

    let config = state
        .backend
        .create_acg_config(intuitionlab_core::NewAcgConfig {
            name: input.name,
            slug: input.slug,
            host: input.host,
            upstream_id: input.upstream_id,
            certificate_ref: input.certificate_ref,
            environment,
            path_mode,
            status,
        })
        .await?;

    Ok(Json(load_acg_config_dto(&state, &config.id).await?))
}

pub async fn create_acg_upstream_target(
    State(state): State<HttpState>,
    Json(input): Json<CreateAcgUpstreamTargetRequestDto>,
) -> HttpResult<Json<AcgUpstreamTargetDto>> {
    let zone = parse_acg_upstream_zone(&input.zone)?;
    let upstream = state
        .backend
        .create_acg_upstream_target(intuitionlab_core::NewAcgUpstreamTarget {
            name: input.name,
            slug: input.slug,
            base_url: input.base_url,
            zone,
        })
        .await?;
    Ok(Json(upstream.into()))
}

pub async fn list_acg_configs(
    State(state): State<HttpState>,
    Query(raw): Query<RawAcgConfigListQuery>,
) -> HttpResult<Json<AcgConfigCollectionDto>> {
    let query = normalize_acg_config_list_query(AcgConfigListQueryDto {
        collection: collection_query_from_parts(raw.page, raw.per_page, raw.sort_by, raw.sort_dir),
        status: raw.status,
        environment: raw.environment,
    })?;
    let collection = query.collection.clone();
    let mut items: Vec<AcgConfigDto> = state
        .backend
        .list_acg_config_views()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    if let Some(status) = query.status.as_deref() {
        items.retain(|item| item.status == status);
    }
    if let Some(environment) = query.environment.as_deref() {
        items.retain(|item| item.environment == environment);
    }
    sort_acg_configs(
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

pub async fn get_acg_config(
    State(state): State<HttpState>,
    Path(id): Path<String>,
) -> HttpResult<Json<Option<AcgConfigDto>>> {
    let item = state
        .backend
        .get_acg_config_view(&id)
        .await?
        .map(Into::into);
    Ok(Json(item))
}

pub async fn list_acg_upstream_targets(
    State(state): State<HttpState>,
    Query(raw): Query<RawAcgUpstreamListQuery>,
) -> HttpResult<Json<AcgUpstreamCollectionDto>> {
    let query = normalize_acg_upstream_list_query(AcgUpstreamListQueryDto {
        collection: collection_query_from_parts(raw.page, raw.per_page, raw.sort_by, raw.sort_dir),
        zone: raw.zone,
    })?;
    let collection = query.collection.clone();
    let mut items: Vec<AcgUpstreamTargetDto> = state
        .backend
        .list_acg_upstream_targets()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    if let Some(zone) = query.zone.as_deref() {
        items.retain(|item| item.zone == zone);
    }
    sort_acg_upstreams(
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

pub async fn update_acg_config(
    State(state): State<HttpState>,
    Path(id): Path<String>,
    Json(input): Json<UpdateAcgConfigRequestDto>,
) -> HttpResult<Json<AcgConfigDto>> {
    let environment = parse_acg_environment(&input.environment)?;
    let path_mode = parse_acg_path_mode(&input.path_mode)?;

    let config = state
        .backend
        .update_acg_config(
            &id,
            intuitionlab_core::UpdateAcgConfig {
                name: input.name,
                host: input.host,
                upstream_id: input.upstream_id,
                certificate_ref: input.certificate_ref,
                environment,
                path_mode,
            },
        )
        .await?;

    Ok(Json(load_acg_config_dto(&state, &config.id).await?))
}

pub async fn update_acg_upstream_target(
    State(state): State<HttpState>,
    Path(id): Path<String>,
    Json(input): Json<UpdateAcgUpstreamTargetRequestDto>,
) -> HttpResult<Json<AcgUpstreamTargetDto>> {
    let zone = parse_acg_upstream_zone(&input.zone)?;
    let upstream = state
        .backend
        .update_acg_upstream_target(
            &id,
            intuitionlab_core::UpdateAcgUpstreamTarget {
                name: input.name,
                base_url: input.base_url,
                zone,
            },
        )
        .await?;
    Ok(Json(upstream.into()))
}

pub async fn delete_acg_config(
    State(state): State<HttpState>,
    Path(id): Path<String>,
) -> HttpResult<StatusCode> {
    state.backend.delete_acg_config(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_acg_upstream_target(
    State(state): State<HttpState>,
    Path(id): Path<String>,
) -> HttpResult<StatusCode> {
    state.backend.delete_acg_upstream_target(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn transition_acg_config_status(
    State(state): State<HttpState>,
    Path(id): Path<String>,
    Json(input): Json<TransitionAcgConfigStatusRequestDto>,
) -> HttpResult<Json<AcgConfigDto>> {
    let target_status = parse_acg_status(&input.target_status)?;
    let config = state
        .backend
        .transition_acg_config_status(&id, target_status)
        .await?;
    Ok(Json(load_acg_config_dto(&state, &config.id).await?))
}

async fn load_acg_config_dto(state: &HttpState, id: &str) -> HttpResult<AcgConfigDto> {
    let view = state
        .backend
        .get_acg_config_view(id)
        .await?
        .ok_or_else(|| {
            intuitionlab_api::ApiError::NotFound(format!("acg config `{id}` not found"))
        })?;
    Ok(view.into())
}

fn sort_acg_configs(items: &mut [AcgConfigDto], sort_by: Option<&str>, descending: bool) {
    match sort_by {
        Some("name") => items.sort_by(|left, right| left.name.cmp(&right.name)),
        Some("status") => items.sort_by(|left, right| left.status.cmp(&right.status)),
        Some("environment") => {
            items.sort_by(|left, right| left.environment.cmp(&right.environment))
        }
        Some("host") => items.sort_by(|left, right| left.host.cmp(&right.host)),
        Some("created_at") => items.sort_by(|left, right| left.created_at.cmp(&right.created_at)),
        _ => {}
    }
    if descending {
        items.reverse();
    }
}

fn sort_acg_upstreams(items: &mut [AcgUpstreamTargetDto], sort_by: Option<&str>, descending: bool) {
    match sort_by {
        Some("name") => items.sort_by(|left, right| left.name.cmp(&right.name)),
        Some("zone") => items.sort_by(|left, right| left.zone.cmp(&right.zone)),
        Some("created_at") => items.sort_by(|left, right| left.created_at.cmp(&right.created_at)),
        _ => {}
    }
    if descending {
        items.reverse();
    }
}
