use crate::error::HttpResult;
use crate::state::HttpState;
use axum::extract::State;
use axum::Json;
use intuitionlab_api::PlatformSummaryDto;

pub async fn get_platform_summary(
    State(state): State<HttpState>,
) -> HttpResult<Json<PlatformSummaryDto>> {
    let insights = state
        .backend
        .list_insights()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    let acg_configs = state
        .backend
        .list_acg_config_views()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    let acg_upstreams = state
        .backend
        .list_acg_upstream_targets()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    let ddp_resources = state
        .backend
        .list_ddp_resources()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    let ddp_events = state
        .backend
        .list_ddp_events()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    let ddp_incidents = state
        .backend
        .list_ddp_incidents()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();

    Ok(Json(PlatformSummaryDto {
        api_status: "ok".to_string(),
        insights,
        acg_configs,
        acg_upstreams,
        ddp_resources,
        ddp_events,
        ddp_incidents,
    }))
}
