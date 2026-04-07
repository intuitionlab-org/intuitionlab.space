use serde::{Deserialize, Serialize};
use surrealdb::types::SurrealValue;

/// 实验室信息（示例实体；content 等模块可扩展）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct LabInfo {
    pub name: String,
    pub tagline: Option<String>,
}

/// 洞察列表项 / 首页预览（content 按此从 DB 取数，app 按此渲染）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct InsightPreview {
    pub id: String,
    pub title: String,
    pub date: String,
}

/// 单篇洞察正文（content 按此从 DB 取数，app 按此渲染）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct InsightDetail {
    pub id: String,
    pub title: String,
    pub date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    pub body: String,
}
