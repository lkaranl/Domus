use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct PingResponse {
    pub message: String,
}

#[utoipa::path(
    get,
    path = "/api/calendar/ping",
    responses(
        (status = 200, description = "Ping do módulo de calendário", body = PingResponse)
    ),
    tag = "Calendar"
)]
pub async fn ping() -> Json<PingResponse> {
    Json(PingResponse {
        message: "Calendar module is healthy".to_string(),
    })
}
