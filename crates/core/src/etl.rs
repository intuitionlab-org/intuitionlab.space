//! 同进程 ETL：SurrealDB → DuckDB（增量 upsert），靠 MVCC 与 serve 读隔离。

use crate::db::duckdb_types::ToSql;
use crate::{DuckDb, InsightPreview, SurrealDb};
use std::sync::Arc;

pub fn ensure_tables(duckdb: &DuckDb) {
    duckdb
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS insight_analytics (
                id    VARCHAR PRIMARY KEY,
                title VARCHAR NOT NULL,
                date  VARCHAR NOT NULL
            );",
        )
        .expect("ensure insight_analytics table");
}

fn upsert_insight(duckdb: &DuckDb, row: &InsightPreview) {
    duckdb
        .execute(
            "INSERT OR REPLACE INTO insight_analytics (id, title, date) VALUES (?, ?, ?)",
            &[&row.id as &dyn ToSql, &row.title, &row.date],
        )
        .expect("upsert insight");
}

/// 从 SurrealDB 读 insight 表，增量写入 DuckDB。
pub async fn run_once(db: &SurrealDb, duckdb_write: Arc<DuckDb>) {
    let mut result = match db
        .query("SELECT string::concat('', meta::id(id)) AS id, title, date FROM insight")
        .await
    {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!(%e, "ETL: SurrealDB query failed");
            return;
        }
    };
    let records: Vec<InsightPreview> = match result.take(0) {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!(%e, "ETL: deserialize failed");
            return;
        }
    };
    let record_count = records.len();
    if let Err(e) = crate::run_duckdb_blocking(duckdb_write, move |duckdb_write| {
        ensure_tables(duckdb_write);
        for row in &records {
            upsert_insight(duckdb_write, row);
        }
        Ok(())
    })
    .await
    {
        tracing::warn!(%e, "ETL: DuckDB sync failed");
        return;
    }
    if record_count == 0 {
        tracing::info!("ETL: no insights to sync");
        return;
    }
    tracing::info!(count = record_count, "ETL: synced insights → DuckDB");
}
