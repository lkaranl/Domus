use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct PingResponse {
    pub message: String,
}

#[utoipa::path(
    get,
    path = "/api/devices/ping",
    responses(
        (status = 200, description = "Ping do módulo de dispositivos", body = PingResponse)
    ),
    tag = "Devices"
)]
pub async fn ping() -> Json<PingResponse> {
    Json(PingResponse {
        message: "Devices module is healthy".to_string(),
    })
}
