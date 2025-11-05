use axum::{extract::{Extension, Path, Query}, http::StatusCode, response::Json};
use sqlx::PgPool;
use uuid::Uuid;
use serde::Deserialize;
use crate::models::{Farmer, CreateFarmer, UpdateFarmer};
use crate::middleware::auth::{AuthenticatedUser, require_role, RequiredRole};

#[derive(Deserialize)]
pub struct FarmerQuery {
    pub coop_id: Option<Uuid>,
}

pub async fn list_farmers(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Query(query): Query<FarmerQuery>,
) -> Result<Json<Vec<Farmer>>, (StatusCode, String)> {
    let farmers = match (user.role, query.coop_id, user.coop_id) {
        (crate::models::UserRole::Admin, Some(coop_id), _) => {
            sqlx::query_as::<_, Farmer>(
                "SELECT * FROM farmers WHERE coop_id = $1 ORDER BY created_at DESC"
            )
            .bind(coop_id)
            .fetch_all(&pool)
            .await
        }
        (crate::models::UserRole::CoopAdmin, _, Some(coop_id)) => {
            sqlx::query_as::<_, Farmer>(
                "SELECT * FROM farmers WHERE coop_id = $1 ORDER BY created_at DESC"
            )
            .bind(coop_id)
            .fetch_all(&pool)
            .await
        }
        (crate::models::UserRole::Farmer, _, _) => {
            sqlx::query_as::<_, Farmer>(
                "SELECT * FROM farmers WHERE user_id = $1"
            )
            .bind(user.user_id)
            .fetch_all(&pool)
            .await
        }
        _ => return Err((StatusCode::FORBIDDEN, "Not authorized".to_string())),
    }
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(farmers))
}

pub async fn get_farmer(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<Farmer>, (StatusCode, String)> {
    let farmer = sqlx::query_as::<_, Farmer>(
        "SELECT * FROM farmers WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .ok_or((StatusCode::NOT_FOUND, "Farmer not found".to_string()))?;

    // Check authorization
    if user.role != crate::models::UserRole::Admin {
        if user.role == crate::models::UserRole::Farmer && farmer.user_id != user.user_id {
            return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
        }
        if user.role == crate::models::UserRole::CoopAdmin {
            let user_coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            if farmer.coop_id != user_coop_id {
                return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
            }
        }
    }

    Ok(Json(farmer))
}

pub async fn create_farmer(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Json(payload): Json<CreateFarmer>,
) -> Result<Json<Farmer>, (StatusCode, String)> {
    // Only co-op admin or admin can create farmers
    if user.role != crate::models::UserRole::Admin {
        let _ = require_role(user.clone(), RequiredRole::CoopAdmin)
            .map_err(|e| (e.0, e.1.to_string()))?;

        if user.coop_id != Some(payload.coop_id) {
            return Err((StatusCode::FORBIDDEN, "Not authorized to create farmers in this cooperative".to_string()));
        }
    }

    // Verify user exists and is not already a farmer
    let existing_farmer = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM farmers WHERE user_id = $1)"
    )
    .bind(&payload.user_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if existing_farmer {
        return Err((StatusCode::CONFLICT, "User is already a farmer".to_string()));
    }

    // Verify user exists
    let user_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM users WHERE id = $1)"
    )
    .bind(&payload.user_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !user_exists {
        return Err((StatusCode::NOT_FOUND, "User not found".to_string()));
    }

    // Verify cooperative exists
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

    // Validate name fields
    if payload.first_name.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "First name cannot be empty".to_string()));
    }
    if payload.last_name.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Last name cannot be empty".to_string()));
    }

    let farmer = sqlx::query_as::<_, Farmer>(
        r#"
        INSERT INTO farmers (coop_id, user_id, first_name, last_name, phone, location)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING *
        "#
    )
    .bind(&payload.coop_id)
    .bind(&payload.user_id)
    .bind(&payload.first_name)
    .bind(&payload.last_name)
    .bind(&payload.phone)
    .bind(&payload.location)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(farmer))
}

pub async fn update_farmer(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateFarmer>,
) -> Result<Json<Farmer>, (StatusCode, String)> {
    let farmer = sqlx::query_as::<_, Farmer>(
        "SELECT * FROM farmers WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .ok_or((StatusCode::NOT_FOUND, "Farmer not found".to_string()))?;

    // Check authorization
    if user.role != crate::models::UserRole::Admin {
        if user.role == crate::models::UserRole::Farmer && farmer.user_id != user.user_id {
            return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
        }
        if user.role == crate::models::UserRole::CoopAdmin {
            let user_coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            if farmer.coop_id != user_coop_id {
                return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
            }
        }
    }

    // Build update query
    let mut set_parts = Vec::new();
    let mut param_count = 1;

    if payload.first_name.is_some() {
        set_parts.push(format!("first_name = ${}", param_count));
        param_count += 1;
    }
    if payload.last_name.is_some() {
        set_parts.push(format!("last_name = ${}", param_count));
        param_count += 1;
    }
    if payload.phone.is_some() {
        set_parts.push(format!("phone = ${}", param_count));
        param_count += 1;
    }
    if payload.location.is_some() {
        set_parts.push(format!("location = ${}", param_count));
        param_count += 1;
    }

    if set_parts.is_empty() {
        return Ok(Json(farmer));
    }

    let query = format!(
        "UPDATE farmers SET {}, updated_at = NOW() WHERE id = ${} RETURNING *",
        set_parts.join(", "),
        param_count
    );

    let mut query_builder = sqlx::query_as::<_, Farmer>(&query);
    
    if let Some(first_name) = &payload.first_name {
        query_builder = query_builder.bind(first_name);
    }
    if let Some(last_name) = &payload.last_name {
        query_builder = query_builder.bind(last_name);
    }
    if let Some(phone) = &payload.phone {
        query_builder = query_builder.bind(phone);
    }
    if let Some(location) = &payload.location {
        query_builder = query_builder.bind(location);
    }
    query_builder = query_builder.bind(id);

    let updated_farmer = query_builder
        .fetch_one(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(updated_farmer))
}

