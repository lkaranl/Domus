use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct PingResponse {
    pub message: String,
}

#[utoipa::path(
    get,
    path = "/api/monitoring/ping",
    responses(
        (status = 200, description = "Ping do módulo de monitoramento", body = PingResponse)
    ),
    tag = "Monitoring"
)]
pub async fn ping() -> Json<PingResponse> {
    Json(PingResponse {
        message: "Monitoring module is healthy".to_string(),
    })
}
