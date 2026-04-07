use intuitionlab_core::ServeConfig;
use std::path::PathBuf;

fn main() {
    dioxus::serve(|| async {
        let config = parse_config();
        intuitionlab_core::init_tracing(&config.log_level).ok();
        let router = intuitionlab_ui::build_app_router(&config)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(router)
    });
}

fn parse_config() -> ServeConfig {
    let port = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8080);
    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let data_dir = std::env::var("DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("./data"));
    let log_level = std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string());
    ServeConfig {
        port,
        host,
        data_dir,
        log_level,
    }
}
