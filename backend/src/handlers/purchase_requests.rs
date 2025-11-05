use axum::{extract::{Extension, Path, Query}, http::StatusCode, response::Json};
use sqlx::PgPool;
use uuid::Uuid;
use serde::Deserialize;
use crate::models::{PurchaseRequest, CreatePurchaseRequest, UpdatePurchaseRequest, PurchaseRequestStatus};
use crate::middleware::auth::{AuthenticatedUser, require_role, RequiredRole};

#[derive(Deserialize)]
pub struct PurchaseRequestQuery {
    pub buyer_id: Option<Uuid>,
    pub coop_id: Option<Uuid>,
    pub status: Option<String>,
}

pub async fn list_purchase_requests(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Query(query): Query<PurchaseRequestQuery>,
) -> Result<Json<Vec<PurchaseRequest>>, (StatusCode, String)> {
    let requests = match user.role {
        crate::models::UserRole::Admin => {
            let mut sql = "SELECT * FROM purchase_requests WHERE 1=1".to_string();
            let mut param_count = 1;

            if let Some(buyer_id) = query.buyer_id {
                sql.push_str(&format!(" AND buyer_id = ${}", param_count));
                param_count += 1;
            }
            if let Some(coop_id) = query.coop_id {
                sql.push_str(&format!(" AND coop_id = ${}", param_count));
                param_count += 1;
            }
            if let Some(ref status) = query.status {
                sql.push_str(&format!(" AND status = ${}", param_count));
                param_count += 1;
            }
            sql.push_str(" ORDER BY created_at DESC");

            let mut query_builder = sqlx::query_as::<_, PurchaseRequest>(&sql);
            if let Some(buyer_id) = query.buyer_id {
                query_builder = query_builder.bind(buyer_id);
            }
            if let Some(coop_id) = query.coop_id {
                query_builder = query_builder.bind(coop_id);
            }
            if let Some(ref status) = query.status {
                query_builder = query_builder.bind(status);
            }
            query_builder.fetch_all(&pool).await
        }
        crate::models::UserRole::Buyer => {
            sqlx::query_as::<_, PurchaseRequest>(
                "SELECT * FROM purchase_requests WHERE buyer_id = $1 ORDER BY created_at DESC"
            )
            .bind(user.user_id)
            .fetch_all(&pool)
            .await
        }
        crate::models::UserRole::CoopAdmin => {
            let coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            let mut sql = "SELECT * FROM purchase_requests WHERE coop_id = $1".to_string();
            let mut param_count = 2;

            if let Some(ref status) = query.status {
                sql.push_str(&format!(" AND status = ${}", param_count));
                param_count += 1;
            }
            sql.push_str(" ORDER BY created_at DESC");

            let mut query_builder = sqlx::query_as::<_, PurchaseRequest>(&sql);
            query_builder = query_builder.bind(coop_id);
            if let Some(ref status) = query.status {
                query_builder = query_builder.bind(status);
            }
            query_builder.fetch_all(&pool).await
        }
        _ => return Err((StatusCode::FORBIDDEN, "Not authorized".to_string())),
    }
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(requests))
}

pub async fn create_purchase_request(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Json(payload): Json<CreatePurchaseRequest>,
) -> Result<Json<PurchaseRequest>, (StatusCode, String)> {
    // Only buyers can create purchase requests
    if user.role != crate::models::UserRole::Buyer {
        return Err((StatusCode::FORBIDDEN, "Only buyers can create purchase requests".to_string()));
    }

    // Validate quantity
    if payload.quantity <= 0.0 {
        return Err((StatusCode::BAD_REQUEST, "Quantity must be greater than zero".to_string()));
    }

    // Validate price if provided
    if let Some(price) = payload.requested_price_per_unit {
        if price <= 0.0 {
            return Err((StatusCode::BAD_REQUEST, "Price must be greater than zero".to_string()));
        }
    }

    // Check if cooperative exists
    let coop_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM cooperatives WHERE id = $1)"
    )
    .bind(&payload.coop_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !coop_exists {
        return Err((StatusCode::NOT_FOUND, "Cooperative not found".to_string()));
    }

    // Verify crop exists
    let crop_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM crops WHERE id = $1)"
    )
    .bind(&payload.crop_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !crop_exists {
        return Err((StatusCode::NOT_FOUND, "Crop not found".to_string()));
    }

    let request = sqlx::query_as::<_, PurchaseRequest>(
        r#"
        INSERT INTO purchase_requests (buyer_id, coop_id, crop_id, quantity, requested_price_per_unit, delivery_location, delivery_date, notes)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING *
        "#
    )
    .bind(user.user_id)
    .bind(&payload.coop_id)
    .bind(&payload.crop_id)
    .bind(&payload.quantity)
    .bind(&payload.requested_price_per_unit)
    .bind(&payload.delivery_location)
    .bind(&payload.delivery_date)
    .bind(&payload.notes)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(request))
}

pub async fn update_purchase_request(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdatePurchaseRequest>,
) -> Result<Json<PurchaseRequest>, (StatusCode, String)> {
    let request = sqlx::query_as::<_, PurchaseRequest>(
        "SELECT * FROM purchase_requests WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .ok_or((StatusCode::NOT_FOUND, "Purchase request not found".to_string()))?;

    // Check authorization
    if user.role != crate::models::UserRole::Admin {
        if user.role == crate::models::UserRole::Buyer && request.buyer_id != user.user_id {
            return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
        }
        if user.role == crate::models::UserRole::CoopAdmin {
            let user_coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            if request.coop_id != user_coop_id {
                return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
            }
        }
    }

    // Validate status transitions
    if let Some(new_status) = &payload.status {
        match (request.status, new_status) {
            (PurchaseRequestStatus::Rejected, _) => {
                return Err((StatusCode::BAD_REQUEST, "Cannot change status of rejected request".to_string()));
            }
            (PurchaseRequestStatus::Completed, _) => {
                return Err((StatusCode::BAD_REQUEST, "Cannot change status of completed request".to_string()));
            }
            (_, PurchaseRequestStatus::Pending) => {
                return Err((StatusCode::BAD_REQUEST, "Cannot revert to pending status".to_string()));
            }
            _ => {} // Valid transitions
        }
    }

    // Build update query
    let mut set_parts = Vec::new();
    let mut param_count = 1;

    if payload.status.is_some() {
        set_parts.push(format!("status = ${}", param_count));
        param_count += 1;
    }
    if payload.notes.is_some() {
        set_parts.push(format!("notes = ${}", param_count));
        param_count += 1;
    }

    if set_parts.is_empty() {
        return Ok(Json(request));
    }

    let query = format!(
        "UPDATE purchase_requests SET {}, updated_at = NOW() WHERE id = ${} RETURNING *",
        set_parts.join(", "),
        param_count
    );

    let mut query_builder = sqlx::query_as::<_, PurchaseRequest>(&query);
    
    if let Some(status) = &payload.status {
        query_builder = query_builder.bind(status);
    }
    if let Some(notes) = &payload.notes {
        query_builder = query_builder.bind(notes);
    }
    query_builder = query_builder.bind(id);

    let updated_request = query_builder
        .fetch_one(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(updated_request))
}

