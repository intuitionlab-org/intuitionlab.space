use crate::{AppError, AppState, ConceptGraph, ConceptGraphEdge, ConceptGraphNode};

use surrealdb::types::SurrealValue;

fn record_id_to_string(id: &surrealdb::types::RecordId) -> String {
    let key = match &id.key {
        surrealdb::types::RecordIdKey::String(value) => value.clone(),
        surrealdb::types::RecordIdKey::Number(value) => value.to_string(),
        other => format!("{other:?}"),
    };

    format!("{}:{}", id.table.as_str(), key)
}

#[derive(Debug, serde::Deserialize, SurrealValue)]
#[surreal(crate = "surrealdb::types")]
struct RawConceptNode {
    id: surrealdb::types::RecordId,
    kind: String,
    title: String,
    summary: String,
    point_name: Option<String>,
    native_faces: Option<Vec<String>>,
    derived_faces: Option<Vec<String>>,
    boundaries: Option<Vec<String>>,
    examples: Option<Vec<String>>,
    details: Option<Vec<String>>,
    status: Option<String>,
    sort: u32,
}

#[derive(Debug, serde::Deserialize, SurrealValue)]
#[surreal(crate = "surrealdb::types")]
struct RawConceptEdge {
    id: surrealdb::types::RecordId,
    kind: String,
    label: String,
    from: String,
    to: String,
    sort: u32,
}

fn concept_seed_surql() -> &'static str {
    include_str!("../../../../architecture/concepts/graph.surql")
}

pub async fn get_concept_graph(_state: &AppState) -> Result<ConceptGraph, AppError> {
    let db = crate::create_surreal(&crate::BackendConfig {
        data_dir: std::path::PathBuf::new(),
        log_level: "info".to_string(),
    })
    .await?;

    db.query(concept_seed_surql())
        .await
        .map_err(|e| AppError::Db(e.to_string()))?;

    let mut result = db
        .query(
            "SELECT * FROM concept_node ORDER BY sort ASC;
             SELECT id, kind, label, from, to, sort FROM concept_edge ORDER BY sort ASC;",
        )
        .await
        .map_err(|e| AppError::Db(e.to_string()))?;

    let raw_nodes: Vec<RawConceptNode> = result.take(0).map_err(|e| AppError::Db(e.to_string()))?;
    let raw_edges: Vec<RawConceptEdge> = result.take(1).map_err(|e| AppError::Db(e.to_string()))?;

    let nodes = raw_nodes
        .into_iter()
        .map(|node| ConceptGraphNode {
            id: record_id_to_string(&node.id),
            kind: node.kind,
            title: node.title,
            summary: node.summary,
            point_name: node.point_name,
            native_faces: node.native_faces.unwrap_or_default(),
            derived_faces: node.derived_faces.unwrap_or_default(),
            boundaries: node.boundaries.unwrap_or_default(),
            examples: node.examples.unwrap_or_default(),
            details: node.details.unwrap_or_default(),
            status: node.status,
            sort: node.sort,
        })
        .collect();

    let edges = raw_edges
        .into_iter()
        .map(|edge| ConceptGraphEdge {
            id: record_id_to_string(&edge.id),
            kind: edge.kind,
            label: edge.label,
            from: edge.from,
            to: edge.to,
            sort: edge.sort,
        })
        .collect();

    Ok(ConceptGraph {
        title: "互联网暴露治理概念图".to_string(),
        nodes,
        edges,
    })
}

#[cfg(test)]
mod tests {
    use super::get_concept_graph;
    use crate::AppState;
    use std::collections::HashMap;
    use std::sync::{Arc, RwLock};

    #[tokio::test]
    async fn concept_graph_seed_smoke() {
        let state = AppState::new(
            None,
            Arc::new(RwLock::new(HashMap::new())),
            Arc::new(RwLock::new(HashMap::new())),
            Arc::new(RwLock::new(HashMap::new())),
            Arc::new(RwLock::new(HashMap::new())),
            Arc::new(RwLock::new(HashMap::new())),
        );

        let graph = get_concept_graph(&state).await.expect("concept graph should load");

        assert!(!graph.nodes.is_empty(), "graph should contain nodes");
        assert!(!graph.edges.is_empty(), "graph should contain edges");
        assert!(graph.nodes.iter().any(|node| node.id == "concept_node:physical"));
        assert!(graph
            .edges
            .iter()
            .any(|edge| edge.from == "physical" && edge.to == "link"));
    }
}
