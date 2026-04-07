use crate::db::duckdb_types::ToSql;
use crate::{run_duckdb_blocking, AppError, AppState, InsightDetail, InsightPreview};

pub async fn list_insights(state: &AppState) -> Result<Vec<InsightPreview>, AppError> {
    match &state.duckdb {
        Some(duck) => {
            run_duckdb_blocking(duck.clone(), |duck| {
                duck.query_rows(
                    "SELECT id, title, date FROM insight_analytics ORDER BY date DESC",
                    &[],
                    |row: &crate::duckdb_types::Row<'_>| {
                        Ok(InsightPreview {
                            id: row.get::<_, String>(0)?,
                            title: row.get::<_, String>(1)?,
                            date: row.get::<_, String>(2)?,
                        })
                    },
                )
            })
            .await
        }
        None => Ok(vec![]),
    }
}

pub async fn get_insight(state: &AppState, id: &str) -> Result<Option<InsightDetail>, AppError> {
    let id = id.to_string();
    match &state.duckdb {
        Some(duck) => {
            run_duckdb_blocking(duck.clone(), move |duck| {
                duck.query_row_optional(
                    "SELECT id, title, date FROM insight_analytics WHERE id = ?",
                    &[&id as &dyn ToSql],
                    |row: &crate::duckdb_types::Row<'_>| {
                        Ok(InsightDetail {
                            id: row.get::<_, String>(0)?,
                            title: row.get::<_, String>(1)?,
                            date: row.get::<_, String>(2)?,
                            subtitle: None,
                            body: "正文内容将从 SurrealDB 加载。".into(),
                        })
                    },
                )
            })
            .await
        }
        None => Ok(None),
    }
}
