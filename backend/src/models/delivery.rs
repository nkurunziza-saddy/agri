use chrono::{DateTime, Utc, NaiveDate};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Delivery {
    pub id: Uuid,
    pub purchase_request_id: Option<Uuid>,
    pub sale_id: Option<Uuid>,
    pub coop_id: Uuid,
    pub buyer_id: Uuid,
    pub delivery_location: String,
    pub delivery_date: NaiveDate,
    pub status: DeliveryStatus,
    pub assigned_to: Option<Uuid>,
    pub distance_km: Option<f64>,
    pub estimated_duration_minutes: Option<i32>,
    pub actual_delivery_time: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryStatus {
    Pending,
    Assigned,
    InTransit,
    Delivered,
    Cancelled,
}

impl sqlx::Type<sqlx::Postgres> for DeliveryStatus {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <&str as sqlx::Type<sqlx::Postgres>>::type_info()
    }
}

impl sqlx::Encode<'_, sqlx::Postgres> for DeliveryStatus {
    fn encode_by_ref(&self, buf: &mut sqlx::postgres::PgArgumentBuffer) -> sqlx::encode::IsNull {
        let s = match self {
            DeliveryStatus::Pending => "pending",
            DeliveryStatus::Assigned => "assigned",
            DeliveryStatus::InTransit => "in_transit",
            DeliveryStatus::Delivered => "delivered",
            DeliveryStatus::Cancelled => "cancelled",
        };
        <&str as sqlx::Encode<sqlx::Postgres>>::encode(s, buf)
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for DeliveryStatus {
    fn decode(value: sqlx::postgres::PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let s = <&str as sqlx::Decode<sqlx::Postgres>>::decode(value)?;
        match s {
            "pending" => Ok(DeliveryStatus::Pending),
            "assigned" => Ok(DeliveryStatus::Assigned),
            "in_transit" => Ok(DeliveryStatus::InTransit),
            "delivered" => Ok(DeliveryStatus::Delivered),
            "cancelled" => Ok(DeliveryStatus::Cancelled),
            _ => Err(format!("Unknown delivery status: {}", s).into()),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateDelivery {
    pub purchase_request_id: Option<Uuid>,
    pub sale_id: Option<Uuid>,
    pub coop_id: Uuid,
    pub buyer_id: Uuid,
    pub delivery_location: String,
    pub delivery_date: NaiveDate,
    pub assigned_to: Option<Uuid>,
    pub distance_km: Option<f64>,
    pub estimated_duration_minutes: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDelivery {
    pub status: Option<DeliveryStatus>,
    pub assigned_to: Option<Uuid>,
    pub distance_km: Option<f64>,
    pub estimated_duration_minutes: Option<i32>,
    pub actual_delivery_time: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

