use axum::{extract::{Extension, Path, Query}, http::StatusCode, response::Json};
use sqlx::PgPool;
use uuid::Uuid;
use serde::Deserialize;
use chrono::Utc;
use crate::models::{Harvest, CreateHarvest, UpdateHarvest, HarvestStats};
use crate::middleware::auth::{AuthenticatedUser, require_role, RequiredRole};

#[derive(Deserialize)]
pub struct HarvestQuery {
    pub farmer_id: Option<Uuid>,
    pub crop_id: Option<Uuid>,
    pub coop_id: Option<Uuid>,
}

pub async fn list_harvests(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Query(query): Query<HarvestQuery>,
) -> Result<Json<Vec<Harvest>>, (StatusCode, String)> {
    let harvests = match user.role {
        crate::models::UserRole::Admin => {
            let mut sql = "SELECT h.* FROM harvests h".to_string();
            let mut conditions = Vec::new();
            let mut param_count = 1;

            if let Some(farmer_id) = query.farmer_id {
                conditions.push(format!("h.farmer_id = ${}", param_count));
                param_count += 1;
            }
            if let Some(crop_id) = query.crop_id {
                conditions.push(format!("h.crop_id = ${}", param_count));
                param_count += 1;
            }
            if let Some(coop_id) = query.coop_id {
                sql = format!("{} JOIN farmers f ON h.farmer_id = f.id", sql);
                conditions.push(format!("f.coop_id = ${}", param_count));
                param_count += 1;
            }

            if !conditions.is_empty() {
                sql = format!("{} WHERE {}", sql, conditions.join(" AND "));
            }
            sql.push_str(" ORDER BY h.harvest_date DESC");

            let mut query_builder = sqlx::query_as::<_, Harvest>(&sql);
            if let Some(farmer_id) = query.farmer_id {
                query_builder = query_builder.bind(farmer_id);
            }
            if let Some(crop_id) = query.crop_id {
                query_builder = query_builder.bind(crop_id);
            }
            if let Some(coop_id) = query.coop_id {
                query_builder = query_builder.bind(coop_id);
            }
            query_builder.fetch_all(&pool).await
        }
        crate::models::UserRole::CoopAdmin => {
            let coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            sqlx::query_as::<_, Harvest>(
                r#"
                SELECT h.* FROM harvests h
                JOIN farmers f ON h.farmer_id = f.id
                WHERE f.coop_id = $1
                ORDER BY h.harvest_date DESC
                "#
            )
            .bind(coop_id)
            .fetch_all(&pool)
            .await
        }
        crate::models::UserRole::Farmer => {
            sqlx::query_as::<_, Harvest>(
                "SELECT h.* FROM harvests h JOIN farmers f ON h.farmer_id = f.id WHERE f.user_id = $1 ORDER BY h.harvest_date DESC"
            )
            .bind(user.user_id)
            .fetch_all(&pool)
            .await
        }
        _ => return Err((StatusCode::FORBIDDEN, "Not authorized".to_string())),
    }
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(harvests))
}

pub async fn create_harvest(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Json(payload): Json<CreateHarvest>,
) -> Result<Json<Harvest>, (StatusCode, String)> {
    // Only farmers can create harvests (or admin/co-op admin on their behalf)
    if user.role == crate::models::UserRole::Buyer {
        return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
    }

    // If not admin, verify farmer belongs to user's coop or is the user themselves
    if user.role != crate::models::UserRole::Admin {
        let farmer = sqlx::query_scalar::<_, Uuid>(
            "SELECT user_id FROM farmers WHERE id = $1"
        )
        .bind(&payload.farmer_id)
        .fetch_optional(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Farmer not found".to_string()))?;

        if user.role == crate::models::UserRole::Farmer && farmer != user.user_id {
            return Err((StatusCode::FORBIDDEN, "Not authorized".to_string()));
        }
    }

    // Validate quantity
    if payload.quantity <= 0.0 {
        return Err((StatusCode::BAD_REQUEST, "Quantity must be greater than zero".to_string()));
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

    let harvest_date = payload.harvest_date.unwrap_or_else(|| Utc::now());

    let harvest = sqlx::query_as::<_, Harvest>(
        r#"
        INSERT INTO harvests (farmer_id, crop_id, quantity, harvest_date, notes)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING *
        "#
    )
    .bind(&payload.farmer_id)
    .bind(&payload.crop_id)
    .bind(&payload.quantity)
    .bind(harvest_date)
    .bind(&payload.notes)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(harvest))
}

pub async fn get_harvest_stats(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
) -> Result<Json<Vec<HarvestStats>>, (StatusCode, String)> {
    let stats = match user.role {
        crate::models::UserRole::Admin => {
            sqlx::query_as::<_, HarvestStats>(
                r#"
                SELECT 
                    SUM(h.quantity) as total_quantity,
                    h.crop_id,
                    c.name as crop_name,
                    COUNT(*) as harvest_count
                FROM harvests h
                JOIN crops c ON h.crop_id = c.id
                GROUP BY h.crop_id, c.name
                ORDER BY total_quantity DESC
                "#
            )
            .fetch_all(&pool)
            .await
        }
        crate::models::UserRole::CoopAdmin => {
            let coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            sqlx::query_as::<_, HarvestStats>(
                r#"
                SELECT 
                    SUM(h.quantity) as total_quantity,
                    h.crop_id,
                    c.name as crop_name,
                    COUNT(*) as harvest_count
                FROM harvests h
                JOIN crops c ON h.crop_id = c.id
                JOIN farmers f ON h.farmer_id = f.id
                WHERE f.coop_id = $1
                GROUP BY h.crop_id, c.name
                ORDER BY total_quantity DESC
                "#
            )
            .bind(coop_id)
            .fetch_all(&pool)
            .await
        }
        crate::models::UserRole::Farmer => {
            sqlx::query_as::<_, HarvestStats>(
                r#"
                SELECT 
                    SUM(h.quantity) as total_quantity,
                    h.crop_id,
                    c.name as crop_name,
                    COUNT(*) as harvest_count
                FROM harvests h
                JOIN crops c ON h.crop_id = c.id
                JOIN farmers f ON h.farmer_id = f.id
                WHERE f.user_id = $1
                GROUP BY h.crop_id, c.name
                ORDER BY total_quantity DESC
                "#
            )
            .bind(user.user_id)
            .fetch_all(&pool)
            .await
        }
        _ => return Err((StatusCode::FORBIDDEN, "Not authorized".to_string())),
    }
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(stats))
}

