//! 数据库连接管理。
//! SurrealDB 嵌入式、DuckDB 分析库（只读给 serve，可写给 ETL）。
//! 外部模块通过本模块暴露的接口操作数据库，不直接依赖 duckdb/surrealdb crate。

use crate::error::AppError;
use crate::BackendConfig;
use duckdb::Config;
use surrealdb::engine::local::{Db, Mem};
use surrealdb::Surreal;

// ── SurrealDB ─────────────────────────────────────────────────────────────

/// SurrealDB 连接类型（当前为嵌入式 Mem；可切换为 RocksDb 持久化）
pub type SurrealDb = Surreal<Db>;

/// 从配置创建 SurrealDB 连接
pub async fn create_surreal(_config: &BackendConfig) -> Result<SurrealDb, AppError> {
    let db = Surreal::new::<Mem>(())
        .await
        .map_err(|e| AppError::Db(e.to_string()))?;
    db.use_ns("intuitionlab")
        .use_db("main")
        .await
        .map_err(|e| AppError::Db(e.to_string()))?;
    Ok(db)
}

// ── DuckDB ────────────────────────────────────────────────────────────────

fn analytics_duckdb_path(data_dir: &std::path::Path) -> std::path::PathBuf {
    data_dir.join("analytics.duckdb")
}

/// DuckDB 连接封装。用 Mutex 使其 Sync，可放入 AppState / Extension。
/// serve 用只读、ETL 用可写，同进程 MVCC。
///
/// 外部模块操作 DuckDB 用到的最小类型集。
/// 调用方 `use intuitionlab_core::duckdb_types::*` 即可，无需依赖 duckdb crate。
pub mod duckdb_types {
    pub use duckdb::{Error as DuckDbError, Row, ToSql};
}

/// 外部模块通过 `execute_batch` / `execute` / `query_rows` / `query_row_optional`
/// 操作数据库，不接触底层 `duckdb::Connection`。
pub struct DuckDb(std::sync::Mutex<duckdb::Connection>);

impl DuckDb {
    /// 只读打开，供 serve 请求路径分析查询。
    pub fn open_readonly(data_dir: &std::path::Path) -> Result<Self, AppError> {
        let path = analytics_duckdb_path(data_dir);
        let config = Config::default()
            .access_mode(duckdb::AccessMode::ReadOnly)
            .map_err(|e| AppError::Db(e.to_string()))?;
        duckdb::Connection::open_with_flags(&path, config)
            .map_err(|e| AppError::Db(e.to_string()))
            .map(|c| DuckDb(std::sync::Mutex::new(c)))
    }

    /// 可写打开，仅供同进程 ETL 使用。
    pub fn open_read_write(data_dir: &std::path::Path) -> Result<Self, AppError> {
        let path = analytics_duckdb_path(data_dir);
        duckdb::Connection::open(&path)
            .map_err(|e| AppError::Db(e.to_string()))
            .map(|c| DuckDb(std::sync::Mutex::new(c)))
    }

    /// 执行一段 DDL/DML 批处理（不返回结果）。
    pub fn execute_batch(&self, sql: &str) -> Result<(), AppError> {
        let conn = self.0.lock().expect("DuckDb mutex poisoned");
        conn.execute_batch(sql)
            .map_err(|e| AppError::Db(e.to_string()))
    }

    /// 执行一条带参数的 SQL（INSERT / UPDATE / DELETE），返回受影响行数。
    pub fn execute(&self, sql: &str, params: &[&dyn duckdb::ToSql]) -> Result<usize, AppError> {
        let conn = self.0.lock().expect("DuckDb mutex poisoned");
        conn.execute(sql, params)
            .map_err(|e| AppError::Db(e.to_string()))
    }

    /// 查询多行，用 `mapper` 将每行映射为 `T`。
    pub fn query_rows<T>(
        &self,
        sql: &str,
        params: &[&dyn duckdb::ToSql],
        mapper: impl Fn(&duckdb::Row<'_>) -> Result<T, duckdb::Error>,
    ) -> Result<Vec<T>, AppError> {
        let conn = self.0.lock().expect("DuckDb mutex poisoned");
        let mut stmt = conn.prepare(sql).map_err(|e| AppError::Db(e.to_string()))?;
        let rows = stmt
            .query_map(params, mapper)
            .map_err(|e| AppError::Db(e.to_string()))?
            .filter_map(|r| r.ok())
            .collect();
        Ok(rows)
    }

    /// 查询单行（可能不存在），用 `mapper` 映射。
    pub fn query_row_optional<T>(
        &self,
        sql: &str,
        params: &[&dyn duckdb::ToSql],
        mapper: impl FnOnce(&duckdb::Row<'_>) -> Result<T, duckdb::Error>,
    ) -> Result<Option<T>, AppError> {
        let conn = self.0.lock().expect("DuckDb mutex poisoned");
        let mut stmt = conn.prepare(sql).map_err(|e| AppError::Db(e.to_string()))?;
        match stmt.query_row(params, mapper) {
            Ok(v) => Ok(Some(v)),
            Err(duckdb::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(AppError::Db(e.to_string())),
        }
    }
}

/// 在 Tokio blocking 线程池上执行 DuckDB 访问，避免绑定到 multi-thread runtime。
pub async fn run_duckdb_blocking<T>(
    duckdb: std::sync::Arc<DuckDb>,
    task: impl FnOnce(&DuckDb) -> Result<T, AppError> + Send + 'static,
) -> Result<T, AppError>
where
    T: Send + 'static,
{
    tokio::task::spawn_blocking(move || task(&duckdb))
        .await
        .map_err(|err| AppError::Db(format!("duckdb blocking task join failed: {err}")))?
}
