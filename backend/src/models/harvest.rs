use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Harvest {
    pub id: Uuid,
    pub farmer_id: Uuid,
    pub crop_id: Uuid,
    pub quantity: f64,
    pub harvest_date: DateTime<Utc>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateHarvest {
    pub farmer_id: Uuid,
    pub crop_id: Uuid,
    pub quantity: f64,
    pub harvest_date: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateHarvest {
    pub crop_id: Option<Uuid>,
    pub quantity: Option<f64>,
    pub harvest_date: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HarvestStats {
    pub total_quantity: f64,
    pub crop_id: Uuid,
    pub crop_name: String,
    pub harvest_count: i64,
}

