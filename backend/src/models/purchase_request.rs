use chrono::{DateTime, Utc, NaiveDate};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PurchaseRequest {
    pub id: Uuid,
    pub buyer_id: Uuid,
    pub coop_id: Uuid,
    pub crop_id: Uuid,
    pub quantity: f64,
    pub requested_price_per_unit: Option<f64>,
    pub delivery_location: Option<String>,
    pub delivery_date: Option<NaiveDate>,
    pub status: PurchaseRequestStatus,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PurchaseRequestStatus {
    Pending,
    Accepted,
    Rejected,
    Completed,
}

impl sqlx::Type<sqlx::Postgres> for PurchaseRequestStatus {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <&str as sqlx::Type<sqlx::Postgres>>::type_info()
    }
}

impl sqlx::Encode<'_, sqlx::Postgres> for PurchaseRequestStatus {
    fn encode_by_ref(&self, buf: &mut sqlx::postgres::PgArgumentBuffer) -> sqlx::encode::IsNull {
        let s = match self {
            PurchaseRequestStatus::Pending => "pending",
            PurchaseRequestStatus::Accepted => "accepted",
            PurchaseRequestStatus::Rejected => "rejected",
            PurchaseRequestStatus::Completed => "completed",
        };
        <&str as sqlx::Encode<sqlx::Postgres>>::encode(s, buf)
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for PurchaseRequestStatus {
    fn decode(value: sqlx::postgres::PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let s = <&str as sqlx::Decode<sqlx::Postgres>>::decode(value)?;
        match s {
            "pending" => Ok(PurchaseRequestStatus::Pending),
            "accepted" => Ok(PurchaseRequestStatus::Accepted),
            "rejected" => Ok(PurchaseRequestStatus::Rejected),
            "completed" => Ok(PurchaseRequestStatus::Completed),
            _ => Err(format!("Unknown purchase request status: {}", s).into()),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreatePurchaseRequest {
    pub coop_id: Uuid,
    pub crop_id: Uuid,
    pub quantity: f64,
    pub requested_price_per_unit: Option<f64>,
    pub delivery_location: Option<String>,
    pub delivery_date: Option<NaiveDate>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePurchaseRequest {
    pub status: Option<PurchaseRequestStatus>,
    pub notes: Option<String>,
}

