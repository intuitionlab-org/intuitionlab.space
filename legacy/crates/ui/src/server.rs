/// 构建 Axum Router：DB 初始化 + ETL + Dioxus SSR。
/// 供 main（dioxus::serve）和 ffi（自管 runtime）共用。
#[cfg(feature = "server")]
pub async fn build_app_router(
    config: &intuitionlab_core::ServeConfig,
) -> Result<axum::Router, intuitionlab_core::AppError> {
    let backend = intuitionlab_core::AppBackend::boot(config.clone()).await?;
    Ok(build_app_router_with_backend(backend))
}

/// 基于既有 backend 构建 Router。
/// 适用于外部宿主先初始化 backend，再按需挂出 HTTP 接口。
#[cfg(feature = "server")]
pub fn build_app_router_with_backend(backend: intuitionlab_core::AppBackend) -> axum::Router {
    build_app_router_with_state(backend.clone_state())
}

/// 基于既有状态构建 Router。
/// 适用于只需要将共享状态挂入 Dioxus/Axum 适配层的场景。
#[cfg(feature = "server")]
pub fn build_app_router_with_state(state: intuitionlab_core::AppState) -> axum::Router {
    use axum::Extension;
    use dioxus::prelude::DioxusRouterExt;
    use dioxus::prelude::ServeConfig;
    use tower_http::services::ServeDir;
    use tower_http::trace::TraceLayer;

    let mut router = axum::Router::new().route(
        "/favicon.ico",
        axum::routing::get(|| async { (axum::http::StatusCode::NO_CONTENT, ()) }),
    );

    // `dx serve` already provisions `/assets` from its generated `public` directory.
    // Only mount the workspace asset dir when running the binary directly.
    if std::env::var_os("DIOXUS_CLI_ENABLED").is_none() {
        router = router.nest_service(
            "/assets",
            ServeDir::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")),
        );
    }

    let dioxus_router = axum::Router::new()
        .serve_dioxus_application(ServeConfig::new(), crate::App)
        .layer(Extension(state))
        .layer(TraceLayer::new_for_http());

    router.merge(dioxus_router)
}
