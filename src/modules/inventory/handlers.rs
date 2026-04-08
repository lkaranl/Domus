use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct PingResponse {
    pub message: String,
}

#[utoipa::path(
    get,
    path = "/api/inventory/ping",
    responses(
        (status = 200, description = "Ping do módulo de inventário", body = PingResponse)
    ),
    tag = "Inventory"
)]
pub async fn ping() -> Json<PingResponse> {
    Json(PingResponse {
        message: "Inventory module is healthy".to_string(),
    })
}
