use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use intuitionlab_api::{
    AcgConfigCollectionDto, AcgUpstreamCollectionDto, ApiErrorEnvelope, CreateAcgConfigRequestDto,
    CreateAcgUpstreamTargetRequestDto, HealthStatusDto, PlatformSummaryDto,
};
use intuitionlab_core::{AppBackend, BackendConfig};
use std::path::PathBuf;
use tower::util::ServiceExt;

async fn boot_backend() -> AppBackend {
    let temp_dir = tempfile::tempdir().expect("create temp dir");
    let config = BackendConfig {
        data_dir: PathBuf::from(temp_dir.path()),
        log_level: "warn".to_string(),
    };

    let backend = AppBackend::boot(config).await.expect("boot backend");
    std::mem::forget(temp_dir);
    backend
}

#[tokio::test]
async fn health_route_returns_ok() {
    let backend = boot_backend().await;
    let app = intuitionlab_http::build_router_with_backend(backend);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .expect("build request"),
        )
        .await
        .expect("health response");

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    let payload: HealthStatusDto = serde_json::from_slice(&body).expect("decode health payload");
    assert_eq!(payload.status, "ok");
}

#[tokio::test]
async fn platform_summary_route_exposes_seeded_insights() {
    let backend = boot_backend().await;
    let app = intuitionlab_http::build_router_with_backend(backend);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/platform/summary")
                .body(Body::empty())
                .expect("build request"),
        )
        .await
        .expect("summary response");

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    let payload: PlatformSummaryDto =
        serde_json::from_slice(&body).expect("decode summary payload");

    assert_eq!(payload.api_status, "ok");
    assert!(!payload.insights.is_empty());
}

#[tokio::test]
async fn acg_routes_accept_json_and_surface_summary_counts() {
    let backend = boot_backend().await;
    let app = intuitionlab_http::build_router_with_backend(backend);

    let upstream_request = CreateAcgUpstreamTargetRequestDto {
        name: "Primary Origin".to_string(),
        slug: "primary-origin".to_string(),
        base_url: "https://api.example.com".to_string(),
        zone: "partner".to_string(),
    };

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/acg/upstreams")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&upstream_request).expect("serialize upstream request"),
                ))
                .expect("build upstream request"),
        )
        .await
        .expect("upstream create response");

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read upstream body");
    let upstream: intuitionlab_api::AcgUpstreamTargetDto =
        serde_json::from_slice(&body).expect("decode upstream payload");
    assert_eq!(upstream.slug, "primary-origin");

    let config_request = CreateAcgConfigRequestDto {
        name: "Primary Gateway".to_string(),
        slug: "primary-gateway".to_string(),
        host: "gateway.example.com".to_string(),
        upstream_id: upstream.id.clone(),
        certificate_ref: Some("cert-primary".to_string()),
        environment: "production".to_string(),
        path_mode: "strip_prefix".to_string(),
        status: Some("ready".to_string()),
    };

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/acg/configs")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_vec(&config_request).expect("serialize config request"),
                ))
                .expect("build config request"),
        )
        .await
        .expect("config create response");

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read config body");
    let config: intuitionlab_api::AcgConfigDto =
        serde_json::from_slice(&body).expect("decode config payload");
    assert_eq!(config.slug, "primary-gateway");

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/acg/upstreams?page=1&per_page=1&zone=partner&sort_by=name&sort_dir=asc")
                .body(Body::empty())
                .expect("build upstream list request"),
        )
        .await
        .expect("upstream list response");

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read upstream list body");
    let upstreams: AcgUpstreamCollectionDto =
        serde_json::from_slice(&body).expect("decode upstream collection payload");

    assert_eq!(upstreams.items.len(), 1);
    assert_eq!(upstreams.page.total_items, 1);
    assert_eq!(
        upstreams.summary.as_ref().map(|summary| summary.total),
        Some(1)
    );
    assert_eq!(upstreams.query.zone.as_deref(), Some("partner"));
    assert_eq!(upstreams.query.collection.per_page, 1);
    assert_eq!(upstreams.items[0].slug, "primary-origin");

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/acg/configs?page=1&per_page=1&status=ready&sort_by=name&sort_dir=asc")
                .body(Body::empty())
                .expect("build config list request"),
        )
        .await
        .expect("config list response");

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read config list body");
    let configs: AcgConfigCollectionDto =
        serde_json::from_slice(&body).expect("decode config collection payload");

    assert_eq!(configs.items.len(), 1);
    assert_eq!(configs.page.total_items, 1);
    assert_eq!(
        configs.summary.as_ref().map(|summary| summary.total),
        Some(1)
    );
    assert_eq!(configs.query.status.as_deref(), Some("ready"));
    assert_eq!(configs.items[0].slug, "primary-gateway");
}

#[tokio::test]
async fn list_routes_validate_collection_queries() {
    let backend = boot_backend().await;
    let app = intuitionlab_http::build_router_with_backend(backend);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/insights?per_page=0")
                .body(Body::empty())
                .expect("build invalid insights request"),
        )
        .await
        .expect("invalid query response");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read invalid query body");
    let payload: ApiErrorEnvelope =
        serde_json::from_slice(&body).expect("decode invalid query payload");

    assert_eq!(payload.error.code, "validation");
    assert!(payload.error.message.contains("per_page"));
}
