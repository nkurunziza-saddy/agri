use axum::{extract::{Extension, Path, Query}, http::StatusCode, response::Json};
use sqlx::PgPool;
use uuid::Uuid;
use serde::Deserialize;
use chrono::Utc;
use crate::models::{Sale, CreateSale, UpdateSale, SaleStats};
use crate::middleware::auth::{AuthenticatedUser, require_role, RequiredRole};

#[derive(Deserialize)]
pub struct SaleQuery {
    pub coop_id: Option<Uuid>,
    pub buyer_id: Option<Uuid>,
    pub crop_id: Option<Uuid>,
}

pub async fn list_sales(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Query(query): Query<SaleQuery>,
) -> Result<Json<Vec<Sale>>, (StatusCode, String)> {
    let sales = match user.role {
        crate::models::UserRole::Admin => {
            let mut sql = "SELECT * FROM sales WHERE 1=1".to_string();
            let mut param_count = 1;

            if let Some(coop_id) = query.coop_id {
                sql.push_str(&format!(" AND coop_id = ${}", param_count));
                param_count += 1;
            }
            if let Some(buyer_id) = query.buyer_id {
                sql.push_str(&format!(" AND buyer_id = ${}", param_count));
                param_count += 1;
            }
            if let Some(crop_id) = query.crop_id {
                sql.push_str(&format!(" AND crop_id = ${}", param_count));
                param_count += 1;
            }
            sql.push_str(" ORDER BY sale_date DESC");

            let mut query_builder = sqlx::query_as::<_, Sale>(&sql);
            if let Some(coop_id) = query.coop_id {
                query_builder = query_builder.bind(coop_id);
            }
            if let Some(buyer_id) = query.buyer_id {
                query_builder = query_builder.bind(buyer_id);
            }
            if let Some(crop_id) = query.crop_id {
                query_builder = query_builder.bind(crop_id);
            }
            query_builder.fetch_all(&pool).await
        }
        crate::models::UserRole::CoopAdmin => {
            let coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            sqlx::query_as::<_, Sale>(
                "SELECT * FROM sales WHERE coop_id = $1 ORDER BY sale_date DESC"
            )
            .bind(coop_id)
            .fetch_all(&pool)
            .await
        }
        crate::models::UserRole::Buyer => {
            sqlx::query_as::<_, Sale>(
                "SELECT * FROM sales WHERE buyer_id = $1 ORDER BY sale_date DESC"
            )
            .bind(user.user_id)
            .fetch_all(&pool)
            .await
        }
        _ => return Err((StatusCode::FORBIDDEN, "Not authorized".to_string())),
    }
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(sales))
}

pub async fn create_sale(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
    Json(payload): Json<CreateSale>,
) -> Result<Json<Sale>, (StatusCode, String)> {
    // Only co-op admin or admin can create sales
    if user.role != crate::models::UserRole::Admin {
        let _ = require_role(user.clone(), RequiredRole::CoopAdmin)
            .map_err(|e| (e.0, e.1.to_string()))?;

        if user.coop_id != Some(payload.coop_id) {
            return Err((StatusCode::FORBIDDEN, "Not authorized to create sales for this cooperative".to_string()));
        }
    }

    // Validate quantity and price
    if payload.quantity <= 0.0 {
        return Err((StatusCode::BAD_REQUEST, "Quantity must be greater than zero".to_string()));
    }
    if payload.price_per_unit <= 0.0 {
        return Err((StatusCode::BAD_REQUEST, "Price must be greater than zero".to_string()));
    }

    // Check available inventory
    let available = sqlx::query_scalar::<_, f64>(
        r#"
        SELECT COALESCE(SUM(h.quantity) - COALESCE(
            (SELECT SUM(quantity) FROM sales WHERE coop_id = $1 AND crop_id = $2), 
            0
        ), 0)
        FROM harvests h
        JOIN farmers f ON h.farmer_id = f.id
        WHERE f.coop_id = $1 AND h.crop_id = $2
        "#
    )
    .bind(&payload.coop_id)
    .bind(&payload.crop_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if available < payload.quantity {
        return Err((StatusCode::BAD_REQUEST, format!("Insufficient inventory. Available: {:.2}, Requested: {:.2}", available, payload.quantity)));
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

    let total_amount = payload.quantity * payload.price_per_unit;
    let sale_date = payload.sale_date.unwrap_or_else(|| Utc::now());

    let sale = sqlx::query_as::<_, Sale>(
        r#"
        INSERT INTO sales (coop_id, buyer_id, crop_id, quantity, price_per_unit, total_amount, sale_date, notes)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING *
        "#
    )
    .bind(&payload.coop_id)
    .bind(&payload.buyer_id)
    .bind(&payload.crop_id)
    .bind(&payload.quantity)
    .bind(&payload.price_per_unit)
    .bind(total_amount)
    .bind(sale_date)
    .bind(&payload.notes)
    .fetch_one(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(sale))
}

pub async fn get_sale_stats(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
) -> Result<Json<SaleStats>, (StatusCode, String)> {
    let stats = match user.role {
        crate::models::UserRole::Admin => {
            sqlx::query_as::<_, SaleStats>(
                r#"
                SELECT 
                    COALESCE(SUM(total_amount), 0) as total_sales,
                    COALESCE(SUM(quantity), 0) as total_quantity,
                    COUNT(*) as sale_count,
                    COALESCE(AVG(price_per_unit), 0) as avg_price_per_unit
                FROM sales
                "#
            )
            .fetch_one(&pool)
            .await
        }
        crate::models::UserRole::CoopAdmin => {
            let coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            sqlx::query_as::<_, SaleStats>(
                r#"
                SELECT 
                    COALESCE(SUM(total_amount), 0) as total_sales,
                    COALESCE(SUM(quantity), 0) as total_quantity,
                    COUNT(*) as sale_count,
                    COALESCE(AVG(price_per_unit), 0) as avg_price_per_unit
                FROM sales
                WHERE coop_id = $1
                "#
            )
            .bind(coop_id)
            .fetch_one(&pool)
            .await
        }
        _ => return Err((StatusCode::FORBIDDEN, "Not authorized".to_string())),
    }
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(stats))
}

