use crate::error::HttpResult;
use crate::state::HttpState;
use axum::extract::State;
use axum::Json;
use intuitionlab_api::ConceptGraphDto;

pub async fn get_concept_graph(
    State(state): State<HttpState>,
) -> HttpResult<Json<ConceptGraphDto>> {
    let graph = state.backend.get_concept_graph().await?;
    Ok(Json(graph.into()))
}
