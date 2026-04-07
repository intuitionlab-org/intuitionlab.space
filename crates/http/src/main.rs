use anyhow::Context;
use intuitionlab_core::{AppBackend, BackendConfig};
use intuitionlab_http::HttpServeConfig;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (backend_config, http_config) = parse_config();
    intuitionlab_core::init_tracing(&backend_config.log_level).ok();
    let backend = AppBackend::boot(backend_config)
        .await
        .context("boot backend")?;
    intuitionlab_http::serve_backend(backend, &http_config)
        .await
        .context("serve http runtime")?;
    Ok(())
}

fn parse_config() -> (BackendConfig, HttpServeConfig) {
    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8080);
    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let data_dir = std::env::var("DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("./data"));
    let log_level = std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string());

    (
        BackendConfig {
            data_dir,
            log_level,
        },
        HttpServeConfig { port, host },
    )
}
