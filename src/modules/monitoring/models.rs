use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct MonitoringLog {
    pub id: i64,
    pub metric_name: String,
    pub metric_value: f64,
    #[serde(skip_deserializing)]
    pub recorded_at: Option<NaiveDateTime>,
}
