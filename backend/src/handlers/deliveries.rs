use axum::{extract::{Extension, Path, Query}, http::StatusCode, response::Json};
use sqlx::PgPool;
use uuid::Uuid;
use serde::Deserialize;
use crate::models::{Delivery, CreateDelivery, UpdateDelivery, DeliveryStatus};
use crate::middleware::auth::{AuthenticatedUser, require_role, RequiredRole};

#[derive(Deserialize)]
pub struct DeliveryQuery {
    pub coop_id: Option<Uuid>,
    pub buyer_id: Option<Uuid>,
    pub status: Option<String>,
}

pub async fn list_deliveries(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Query(query): Query<DeliveryQuery>,
) -> Result<Json<Vec<Delivery>>, (StatusCode, String)> {
    let deliveries = match user.role {
        crate::models::UserRole::Admin => {
            let mut sql = "SELECT * FROM deliveries WHERE 1=1".to_string();
            let mut param_count = 1;

            if let Some(coop_id) = query.coop_id {
                sql.push_str(&format!(" AND coop_id = ${}", param_count));
                param_count += 1;
            }
            if let Some(buyer_id) = query.buyer_id {
                sql.push_str(&format!(" AND buyer_id = ${}", param_count));
                param_count += 1;
            }
            if let Some(ref status) = query.status {
                sql.push_str(&format!(" AND status = ${}", param_count));
                param_count += 1;
            }
            sql.push_str(" ORDER BY delivery_date DESC");

            let mut query_builder = sqlx::query_as::<_, Delivery>(&sql);
            if let Some(coop_id) = query.coop_id {
                query_builder = query_builder.bind(coop_id);
            }
            if let Some(buyer_id) = query.buyer_id {
                query_builder = query_builder.bind(buyer_id);
            }
            if let Some(ref status) = query.status {
                query_builder = query_builder.bind(status);
            }
            query_builder.fetch_all(&pool).await
        }
        crate::models::UserRole::Buyer => {
            sqlx::query_as::<_, Delivery>(
                "SELECT * FROM deliveries WHERE buyer_id = $1 ORDER BY delivery_date DESC"
            )
            .bind(user.user_id)
            .fetch_all(&pool)
            .await
        }
        crate::models::UserRole::CoopAdmin => {
            let coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            let mut sql = "SELECT * FROM deliveries WHERE coop_id = $1".to_string();
            let mut param_count = 2;

            if let Some(ref status) = query.status {
                sql.push_str(&format!(" AND status = ${}", param_count));
                param_count += 1;
            }
            sql.push_str(" ORDER BY delivery_date DESC");

            let mut query_builder = sqlx::query_as::<_, Delivery>(&sql);
            query_builder = query_builder.bind(coop_id);
            if let Some(ref status) = query.status {
                query_builder = query_builder.bind(status);
            }
            query_builder.fetch_all(&pool).await
        }
        _ => return Err((StatusCode::FORBIDDEN, "Not authorized".to_string())),
    }
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(deliveries))
}

pub async fn create_delivery(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Json(payload): Json<CreateDelivery>,
) -> Result<Json<Delivery>, (StatusCode, String)> {
    // Only co-op admin or admin can create deliveries
    if user.role != crate::models::UserRole::Admin {
        let _ = require_role(user.clone(), RequiredRole::CoopAdmin)
            .map_err(|e| (e.0, e.1.to_string()))?;

        if user.coop_id != Some(payload.coop_id) {
            return Err((StatusCode::FORBIDDEN, "Not authorized to create deliveries for this cooperative".to_string()));
        }
    }

    // Validate delivery location is not empty
    if payload.delivery_location.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Delivery location cannot be empty".to_string()));
    }

    // Validate assigned_to belongs to the coop
    if let Some(assigned_to) = &payload.assigned_to {
        let farmer_exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM farmers WHERE id = $1 AND coop_id = $2)"
        )
        .bind(assigned_to)
        .bind(&payload.coop_id)
        .fetch_one(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        
        if !farmer_exists {
            return Err((StatusCode::BAD_REQUEST, "Assigned farmer must belong to this cooperative".to_string()));
        }
    }

    let delivery = sqlx::query_as::<_, Delivery>(
        r#"
        INSERT INTO deliveries (purchase_request_id, sale_id, coop_id, buyer_id, delivery_location, delivery_date, assigned_to, distance_km, estimated_duration_minutes, notes)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING *
        "#
    )
    .bind(&payload.purchase_request_id)
    .bind(&payload.sale_id)
    .bind(&payload.coop_id)
    .bind(&payload.buyer_id)
    .bind(&payload.delivery_location)
    .bind(&payload.delivery_date)
    .bind(&payload.assigned_to)
    .bind(&payload.distance_km)
    .bind(&payload.estimated_duration_minutes)
    .bind(&payload.notes)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(delivery))
}

pub async fn update_delivery(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateDelivery>,
) -> Result<Json<Delivery>, (StatusCode, String)> {
    let delivery = sqlx::query_as::<_, Delivery>(
        "SELECT * FROM deliveries WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .ok_or((StatusCode::NOT_FOUND, "Delivery not found".to_string()))?;

    // Check authorization
    if user.role != crate::models::UserRole::Admin {
        if user.role == crate::models::UserRole::CoopAdmin {
            let user_coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            if delivery.coop_id != user_coop_id {
                return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
            }
        }
        if user.role == crate::models::UserRole::Buyer && delivery.buyer_id != user.user_id {
            return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
        }
    }

    // Validate assigned_to belongs to the coop
    if let Some(assigned_to) = &payload.assigned_to {
        let farmer_exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM farmers WHERE id = $1 AND coop_id = $2)"
        )
        .bind(assigned_to)
        .bind(&delivery.coop_id)
        .fetch_one(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        
        if !farmer_exists {
            return Err((StatusCode::BAD_REQUEST, "Assigned farmer must belong to this cooperative".to_string()));
        }
    }

    // Build update query
    let mut set_parts = Vec::new();
    let mut param_count = 1;

    if payload.status.is_some() {
        set_parts.push(format!("status = ${}", param_count));
        param_count += 1;
    }
    if payload.assigned_to.is_some() {
        set_parts.push(format!("assigned_to = ${}", param_count));
        param_count += 1;
    }
    if payload.distance_km.is_some() {
        set_parts.push(format!("distance_km = ${}", param_count));
        param_count += 1;
    }
    if payload.estimated_duration_minutes.is_some() {
        set_parts.push(format!("estimated_duration_minutes = ${}", param_count));
        param_count += 1;
    }
    if payload.actual_delivery_time.is_some() {
        set_parts.push(format!("actual_delivery_time = ${}", param_count));
        param_count += 1;
    }
    if payload.notes.is_some() {
        set_parts.push(format!("notes = ${}", param_count));
        param_count += 1;
    }

    if set_parts.is_empty() {
        return Ok(Json(delivery));
    }

    let query = format!(
        "UPDATE deliveries SET {}, updated_at = NOW() WHERE id = ${} RETURNING *",
        set_parts.join(", "),
        param_count
    );

    let mut query_builder = sqlx::query_as::<_, Delivery>(&query);
    
    if let Some(status) = &payload.status {
        query_builder = query_builder.bind(status);
    }
    if let Some(assigned_to) = &payload.assigned_to {
        query_builder = query_builder.bind(assigned_to);
    }
    if let Some(distance_km) = &payload.distance_km {
        query_builder = query_builder.bind(distance_km);
    }
    if let Some(estimated_duration_minutes) = &payload.estimated_duration_minutes {
        query_builder = query_builder.bind(estimated_duration_minutes);
    }
    if let Some(actual_delivery_time) = &payload.actual_delivery_time {
        query_builder = query_builder.bind(actual_delivery_time);
    }
    if let Some(notes) = &payload.notes {
        query_builder = query_builder.bind(notes);
    }
    query_builder = query_builder.bind(id);

    let updated_delivery = query_builder
        .fetch_one(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(updated_delivery))
}

