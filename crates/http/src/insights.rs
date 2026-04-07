use crate::collection::{build_collection_response, collection_query_from_parts, is_descending};
use crate::error::HttpResult;
use crate::state::HttpState;
use axum::extract::{Path, Query, State};
use axum::Json;
use intuitionlab_api::parsing::normalize_insights_list_query;
use intuitionlab_api::{
    CollectionSummaryDto, InsightCollectionDto, InsightDetailDto, InsightPreviewDto,
    InsightsListQueryDto,
};
use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
pub(crate) struct RawInsightsListQuery {
    page: Option<u32>,
    per_page: Option<u32>,
    sort_by: Option<String>,
    sort_dir: Option<String>,
}

pub async fn list_insights(
    State(state): State<HttpState>,
    Query(raw): Query<RawInsightsListQuery>,
) -> HttpResult<Json<InsightCollectionDto>> {
    let query = normalize_insights_list_query(InsightsListQueryDto {
        collection: collection_query_from_parts(raw.page, raw.per_page, raw.sort_by, raw.sort_dir),
    })?;
    let collection = query.collection.clone();
    let mut items: Vec<InsightPreviewDto> = state
        .backend
        .list_insights()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    sort_insights(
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

pub async fn get_insight(
    State(state): State<HttpState>,
    Path(id): Path<String>,
) -> HttpResult<Json<Option<InsightDetailDto>>> {
    let item = state.backend.get_insight(&id).await?.map(Into::into);
    Ok(Json(item))
}

fn sort_insights(items: &mut [InsightPreviewDto], sort_by: Option<&str>, descending: bool) {
    match sort_by {
        Some("title") => items.sort_by(|left, right| left.title.cmp(&right.title)),
        Some("date") => items.sort_by(|left, right| left.date.cmp(&right.date)),
        _ => {}
    }
    if descending {
        items.reverse();
    }
}
