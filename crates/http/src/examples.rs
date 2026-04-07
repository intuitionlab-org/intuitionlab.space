use crate::error::{HttpApiError, HttpResult};
use crate::state::HttpState;
use axum::extract::State;
use axum::Json;
use serde_json::Value;

pub async fn get_demo_chart_option(State(_state): State<HttpState>) -> HttpResult<Json<Value>> {
    let chart = build_demo_chart();
    let value = serde_json::to_value(chart)
        .map_err(|error| HttpApiError(intuitionlab_api::ApiError::Internal(error.to_string())))?;
    Ok(Json(value))
}

fn build_demo_chart() -> charming::Chart {
    use charming::component::{Axis, Title};
    use charming::element::AxisType;
    use charming::series::Line;

    charming::Chart::new()
        .title(Title::new().text("示例折线图（Charming + ECharts）"))
        .x_axis(
            Axis::new()
                .type_(AxisType::Category)
                .data(vec!["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]),
        )
        .y_axis(Axis::new().type_(AxisType::Value))
        .series(Line::new().data(vec![150, 230, 224, 218, 135, 147, 260]))
}
