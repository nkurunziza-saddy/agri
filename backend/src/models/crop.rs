use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Crop {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub unit: String, // e.g., "kg", "tons", "bunches"
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCrop {
    pub name: String,
    pub description: Option<String>,
    pub unit: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCrop {
    pub name: Option<String>,
    pub description: Option<String>,
    pub unit: Option<String>,
}

