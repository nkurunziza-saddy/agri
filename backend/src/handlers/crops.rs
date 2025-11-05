use axum::{extract::Extension, http::StatusCode, response::Json};
use sqlx::PgPool;
use crate::models::{Crop, CreateCrop, UpdateCrop};
use crate::middleware::auth::{AuthenticatedUser, require_role, RequiredRole};

pub async fn list_crops(
    Extension(pool): Extension<PgPool>,
) -> Result<Json<Vec<Crop>>, (StatusCode, String)> {
    let crops = sqlx::query_as::<_, Crop>(
        "SELECT * FROM crops ORDER BY name ASC"
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(crops))
}

pub async fn create_crop(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Json(payload): Json<CreateCrop>,
) -> Result<Json<Crop>, (StatusCode, String)> {
    // Only admin can create crops
    let _ = require_role(user, RequiredRole::Admin)
        .map_err(|e| (e.0, e.1.to_string()))?;

    // Validate name is not empty
    if payload.name.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Crop name cannot be empty".to_string()));
    }

    // Validate unit is not empty
    if payload.unit.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Unit cannot be empty".to_string()));
    }

    let crop = sqlx::query_as::<_, Crop>(
        r#"
        INSERT INTO crops (name, description, unit)
        VALUES ($1, $2, $3)
        RETURNING *
        "#
    )
    .bind(&payload.name)
    .bind(&payload.description)
    .bind(&payload.unit)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(crop))
}

