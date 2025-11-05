use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Payment {
    pub id: Uuid,
    pub farmer_id: Uuid,
    pub sale_id: Uuid,
    pub amount: f64,
    pub payment_date: DateTime<Utc>,
    pub payment_method: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreatePayment {
    pub farmer_id: Uuid,
    pub sale_id: Uuid,
    pub amount: f64,
    pub payment_date: Option<DateTime<Utc>>,
    pub payment_method: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct FarmerEarnings {
    pub farmer_id: Uuid,
    pub farmer_name: String,
    pub total_earnings: f64,
    pub payment_count: i64,
}

