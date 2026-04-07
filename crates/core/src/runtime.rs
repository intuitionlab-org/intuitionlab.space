use crate::{create_surreal, AppError, AppState, BackendConfig, DuckDb};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Build the shared application state used by HTTP and direct FFI entrypoints.
pub async fn bootstrap_app_state(config: &BackendConfig) -> Result<AppState, AppError> {
    let _ = std::fs::create_dir_all(&config.data_dir);

    let db = create_surreal(config).await?;
    seed_insights(&db).await?;

    let duckdb = initialize_analytics_store(config, &db).await?;

    Ok(AppState::new(
        duckdb,
        Arc::new(RwLock::new(HashMap::new())),
        Arc::new(RwLock::new(HashMap::new())),
        Arc::new(RwLock::new(HashMap::new())),
        Arc::new(RwLock::new(HashMap::new())),
        Arc::new(RwLock::new(HashMap::new())),
    ))
}

async fn seed_insights(db: &crate::SurrealDb) -> Result<(), AppError> {
    db.query(
        "UPSERT insight:1 SET title = '蜜罐流量中的异常模式识别', date = '2026.03';
         UPSERT insight:2 SET title = '基于 LLM 的入侵意图推理', date = '2026.02';
         UPSERT insight:3 SET title = '欺骗网络空间的博弈论建模', date = '2026.01';",
    )
    .await
    .map_err(|e| AppError::Db(e.to_string()))?;

    tracing::info!("seed: 3 insights written to SurrealDB");
    Ok(())
}

async fn initialize_analytics_store(
    config: &BackendConfig,
    db: &crate::SurrealDb,
) -> Result<Option<Arc<DuckDb>>, AppError> {
    let duckdb_write = Arc::new(DuckDb::open_read_write(&config.data_dir)?);
    crate::etl::run_once(db, duckdb_write.clone()).await;
    drop(duckdb_write);

    match DuckDb::open_readonly(&config.data_dir) {
        Ok(db) => Ok(Some(Arc::new(db))),
        Err(e) => {
            tracing::warn!(%e, "DuckDB readonly open skipped");
            Ok(None)
        }
    }
}
