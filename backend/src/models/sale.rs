use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Sale {
    pub id: Uuid,
    pub coop_id: Uuid,
    pub buyer_id: Option<Uuid>,
    pub crop_id: Uuid,
    pub quantity: f64,
    pub price_per_unit: f64,
    pub total_amount: f64,
    pub sale_date: DateTime<Utc>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSale {
    pub coop_id: Uuid,
    pub buyer_id: Option<Uuid>,
    pub crop_id: Uuid,
    pub quantity: f64,
    pub price_per_unit: f64,
    pub sale_date: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSale {
    pub buyer_id: Option<Uuid>,
    pub crop_id: Option<Uuid>,
    pub quantity: Option<f64>,
    pub price_per_unit: Option<f64>,
    pub sale_date: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SaleStats {
    pub total_sales: f64,
    pub total_quantity: f64,
    pub sale_count: i64,
    pub avg_price_per_unit: f64,
}

