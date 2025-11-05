use axum::{extract::{Extension, Path}, http::StatusCode, response::Json};
use sqlx::PgPool;
use uuid::Uuid;
use crate::models::{Cooperative, CreateCooperative, UpdateCooperative};
use crate::middleware::auth::{AuthenticatedUser, require_role, RequiredRole};

pub async fn list_coops(
    Extension(pool): Extension<PgPool>,
) -> Result<Json<Vec<Cooperative>>, (StatusCode, String)> {
    let coops = sqlx::query_as::<_, Cooperative>(
        "SELECT * FROM cooperatives ORDER BY created_at DESC"
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(coops))
}

pub async fn get_coop(
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<Cooperative>, (StatusCode, String)> {
    let coop = sqlx::query_as::<_, Cooperative>(
        "SELECT * FROM cooperatives WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .ok_or((StatusCode::NOT_FOUND, "Cooperative not found".to_string()))?;

    Ok(Json(coop))
}

pub async fn create_coop(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Json(payload): Json<CreateCooperative>,
) -> Result<Json<Cooperative>, (StatusCode, String)> {
    // Only admin can create coops
    let _ = require_role(user, RequiredRole::Admin)
        .map_err(|e| (e.0, e.1.to_string()))?;

    // Validate name is not empty
    if payload.name.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Cooperative name cannot be empty".to_string()));
    }

    let coop = sqlx::query_as::<_, Cooperative>(
        r#"
        INSERT INTO cooperatives (name, description, location, contact_email, contact_phone)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING *
        "#
    )
    .bind(&payload.name)
    .bind(&payload.description)
    .bind(&payload.location)
    .bind(&payload.contact_email)
    .bind(&payload.contact_phone)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(coop))
}

pub async fn update_coop(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateCooperative>,
) -> Result<Json<Cooperative>, (StatusCode, String)> {
    // Check if user is admin or co-op admin of this coop
    if user.role != crate::models::UserRole::Admin {
        let coop = sqlx::query_as::<_, Cooperative>(
            "SELECT * FROM cooperatives WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Cooperative not found".to_string()))?;

        if user.coop_id != Some(id) {
            return Err((StatusCode::FORBIDDEN, "Not authorized to update this cooperative".to_string()));
        }
    }

    // Build update query dynamically
    let mut set_parts = Vec::new();
    let mut param_count = 1;

    if let Some(name) = &payload.name {
        set_parts.push(format!("name = ${}", param_count));
        param_count += 1;
    }
    if let Some(description) = &payload.description {
        set_parts.push(format!("description = ${}", param_count));
        param_count += 1;
    }
    if let Some(location) = &payload.location {
        set_parts.push(format!("location = ${}", param_count));
        param_count += 1;
    }
    if let Some(contact_email) = &payload.contact_email {
        set_parts.push(format!("contact_email = ${}", param_count));
        param_count += 1;
    }
    if let Some(contact_phone) = &payload.contact_phone {
        set_parts.push(format!("contact_phone = ${}", param_count));
        param_count += 1;
    }

    if set_parts.is_empty() {
        return get_coop(Extension(pool), Path(id)).await;
    }

    let query = format!(
        "UPDATE cooperatives SET {}, updated_at = NOW() WHERE id = ${} RETURNING *",
        set_parts.join(", "),
        param_count
    );

    let mut query_builder = sqlx::query_as::<_, Cooperative>(&query);
    
    if let Some(name) = &payload.name {
        query_builder = query_builder.bind(name);
    }
    if let Some(description) = &payload.description {
        query_builder = query_builder.bind(description);
    }
    if let Some(location) = &payload.location {
        query_builder = query_builder.bind(location);
    }
    if let Some(contact_email) = &payload.contact_email {
        query_builder = query_builder.bind(contact_email);
    }
    if let Some(contact_phone) = &payload.contact_phone {
        query_builder = query_builder.bind(contact_phone);
    }
    query_builder = query_builder.bind(id);

    let coop = query_builder
        .fetch_one(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(coop))
}

pub async fn get_coop_members(
    Extension(pool): Extension<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<crate::models::Farmer>>, (StatusCode, String)> {
    let farmers = sqlx::query_as::<_, crate::models::Farmer>(
        "SELECT * FROM farmers WHERE coop_id = $1 ORDER BY created_at DESC"
    )
    .bind(id)
    .fetch_all(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(farmers))
}

