mod acg;
mod collection;
mod concepts;
pub mod config;
mod ddp;
mod error;
mod examples;
mod insights;
mod platform;
mod state;

use axum::routing::{delete, get, post, put};
use axum::Router;
pub use config::HttpServeConfig;
use state::HttpState;
use tower_http::trace::TraceLayer;

pub fn build_router_with_backend(backend: intuitionlab_core::AppBackend) -> Router {
    let state = HttpState::new(backend);
    Router::new()
        .route(intuitionlab_api::routes::HEALTH, get(health))
        .route(
            intuitionlab_api::routes::PLATFORM_SUMMARY,
            get(platform::get_platform_summary),
        )
        .route(
            intuitionlab_api::routes::INSIGHTS,
            get(insights::list_insights),
        )
        .route(
            intuitionlab_api::routes::INSIGHT_DETAIL,
            get(insights::get_insight),
        )
        .route(
            intuitionlab_api::routes::EXAMPLE_CHART,
            get(examples::get_demo_chart_option),
        )
        .route(
            intuitionlab_api::routes::CONCEPT_GRAPH,
            get(concepts::get_concept_graph),
        )
        .route(
            intuitionlab_api::routes::acg::CONFIGS,
            get(acg::list_acg_configs).post(acg::create_acg_config),
        )
        .route(
            intuitionlab_api::routes::acg::CONFIG_DETAIL,
            get(acg::get_acg_config)
                .put(acg::update_acg_config)
                .delete(acg::delete_acg_config),
        )
        .route(
            intuitionlab_api::routes::acg::CONFIG_STATUS,
            post(acg::transition_acg_config_status),
        )
        .route(
            intuitionlab_api::routes::acg::UPSTREAMS,
            get(acg::list_acg_upstream_targets).post(acg::create_acg_upstream_target),
        )
        .route(
            intuitionlab_api::routes::acg::UPSTREAM_DETAIL,
            put(acg::update_acg_upstream_target).delete(acg::delete_acg_upstream_target),
        )
        .route(
            intuitionlab_api::routes::ddp::RESOURCES,
            get(ddp::list_ddp_resources).post(ddp::create_ddp_resource),
        )
        .route(
            intuitionlab_api::routes::ddp::RESOURCE_DETAIL,
            delete(ddp::delete_ddp_resource),
        )
        .route(
            intuitionlab_api::routes::ddp::EVENTS,
            get(ddp::list_ddp_events).post(ddp::create_ddp_event),
        )
        .route(
            intuitionlab_api::routes::ddp::EVENT_DETAIL,
            delete(ddp::delete_ddp_event),
        )
        .route(
            intuitionlab_api::routes::ddp::INCIDENTS,
            get(ddp::list_ddp_incidents).post(ddp::create_ddp_incident),
        )
        .route(
            intuitionlab_api::routes::ddp::INCIDENT_DETAIL,
            delete(ddp::delete_ddp_incident),
        )
        .with_state(state)
        .layer(TraceLayer::new_for_http())
}

pub async fn serve_backend(
    backend: intuitionlab_core::AppBackend,
    config: &HttpServeConfig,
) -> Result<(), intuitionlab_core::AppError> {
    let router = build_router_with_backend(backend);
    let listener = tokio::net::TcpListener::bind((config.host.as_str(), config.port))
        .await
        .map_err(|error| intuitionlab_core::AppError::Bind(error.to_string()))?;
    axum::serve(listener, router)
        .await
        .map_err(|error| intuitionlab_core::AppError::Bind(error.to_string()))
}

async fn health() -> axum::Json<intuitionlab_api::HealthStatusDto> {
    axum::Json(intuitionlab_api::HealthStatusDto {
        status: "ok".to_string(),
    })
}
