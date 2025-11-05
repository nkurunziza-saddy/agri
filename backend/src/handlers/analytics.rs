use axum::{extract::Extension, http::StatusCode, response::Json};
use sqlx::PgPool;
use serde::Serialize;
use crate::middleware::auth::AuthenticatedUser;

#[derive(Debug, Serialize)]
pub struct AnalyticsSummary {
    pub total_harvests: i64,
    pub total_sales: f64,
    pub total_farmers: i64,
    pub recent_harvests: Vec<RecentHarvest>,
    pub top_crops: Vec<TopCrop>,
}

#[derive(Debug, Serialize)]
pub struct RecentHarvest {
    pub id: uuid::Uuid,
    pub crop_name: String,
    pub quantity: f64,
    pub harvest_date: chrono::DateTime<chrono::Utc>,
    pub farmer_name: String,
}

#[derive(Debug, Serialize)]
pub struct TopCrop {
    pub crop_id: uuid::Uuid,
    pub crop_name: String,
    pub total_quantity: f64,
    pub unit: String,
}

#[derive(Debug, Serialize)]
pub struct EarningsByFarmer {
    pub farmer_id: uuid::Uuid,
    pub farmer_name: String,
    pub total_earnings: f64,
    pub payment_count: i64,
}

pub async fn get_summary(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
) -> Result<Json<AnalyticsSummary>, (StatusCode, String)> {
    let (total_harvests, total_sales, total_farmers) = match user.role {
        crate::models::UserRole::Admin => {
            sqlx::query_as::<_, (i64, f64, i64)>(
                r#"
                SELECT 
                    (SELECT COUNT(*) FROM harvests) as total_harvests,
                    (SELECT COALESCE(SUM(total_amount), 0) FROM sales) as total_sales,
                    (SELECT COUNT(*) FROM farmers) as total_farmers
                "#
            )
            .fetch_one(&pool)
            .await
        }
        crate::models::UserRole::CoopAdmin => {
            let coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            sqlx::query_as::<_, (i64, f64, i64)>(
                r#"
                SELECT 
                    (SELECT COUNT(*) FROM harvests h JOIN farmers f ON h.farmer_id = f.id WHERE f.coop_id = $1) as total_harvests,
                    (SELECT COALESCE(SUM(total_amount), 0) FROM sales WHERE coop_id = $1) as total_sales,
                    (SELECT COUNT(*) FROM farmers WHERE coop_id = $1) as total_farmers
                "#
            )
            .bind(coop_id)
            .fetch_one(&pool)
            .await
        }
        crate::models::UserRole::Farmer => {
            sqlx::query_as::<_, (i64, f64, i64)>(
                r#"
                SELECT 
                    (SELECT COUNT(*) FROM harvests h JOIN farmers f ON h.farmer_id = f.id WHERE f.user_id = $1) as total_harvests,
                    0 as total_sales,
                    1 as total_farmers
                "#
            )
            .bind(user.user_id)
            .fetch_one(&pool)
            .await
        }
        _ => return Err((StatusCode::FORBIDDEN, "Not authorized".to_string())),
    }
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let recent_harvests = match user.role {
        crate::models::UserRole::Admin => {
            sqlx::query_as::<_, RecentHarvest>(
                r#"
                SELECT 
                    h.id,
                    c.name as crop_name,
                    h.quantity,
                    h.harvest_date,
                    (f.first_name || ' ' || f.last_name) as farmer_name
                FROM harvests h
                JOIN crops c ON h.crop_id = c.id
                JOIN farmers f ON h.farmer_id = f.id
                ORDER BY h.harvest_date DESC
                LIMIT 10
                "#
            )
            .fetch_all(&pool)
            .await
        }
        crate::models::UserRole::CoopAdmin => {
            let coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            sqlx::query_as::<_, RecentHarvest>(
                r#"
                SELECT 
                    h.id,
                    c.name as crop_name,
                    h.quantity,
                    h.harvest_date,
                    (f.first_name || ' ' || f.last_name) as farmer_name
                FROM harvests h
                JOIN crops c ON h.crop_id = c.id
                JOIN farmers f ON h.farmer_id = f.id
                WHERE f.coop_id = $1
                ORDER BY h.harvest_date DESC
                LIMIT 10
                "#
            )
            .bind(coop_id)
            .fetch_all(&pool)
            .await
        }
        crate::models::UserRole::Farmer => {
            sqlx::query_as::<_, RecentHarvest>(
                r#"
                SELECT 
                    h.id,
                    c.name as crop_name,
                    h.quantity,
                    h.harvest_date,
                    (f.first_name || ' ' || f.last_name) as farmer_name
                FROM harvests h
                JOIN crops c ON h.crop_id = c.id
                JOIN farmers f ON h.farmer_id = f.id
                WHERE f.user_id = $1
                ORDER BY h.harvest_date DESC
                LIMIT 10
                "#
            )
            .bind(user.user_id)
            .fetch_all(&pool)
            .await
        }
        _ => return Err((StatusCode::FORBIDDEN, "Not authorized".to_string())),
    }
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let top_crops = match user.role {
        crate::models::UserRole::Admin => {
            sqlx::query_as::<_, TopCrop>(
                r#"
                SELECT 
                    c.id as crop_id,
                    c.name as crop_name,
                    COALESCE(SUM(h.quantity), 0) as total_quantity,
                    c.unit
                FROM crops c
                LEFT JOIN harvests h ON h.crop_id = c.id
                GROUP BY c.id, c.name, c.unit
                ORDER BY total_quantity DESC
                LIMIT 10
                "#
            )
            .fetch_all(&pool)
            .await
        }
        crate::models::UserRole::CoopAdmin => {
            let coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            sqlx::query_as::<_, TopCrop>(
                r#"
                SELECT 
                    c.id as crop_id,
                    c.name as crop_name,
                    COALESCE(SUM(h.quantity), 0) as total_quantity,
                    c.unit
                FROM crops c
                JOIN harvests h ON h.crop_id = c.id
                JOIN farmers f ON h.farmer_id = f.id
                WHERE f.coop_id = $1
                GROUP BY c.id, c.name, c.unit
                HAVING COALESCE(SUM(h.quantity), 0) > 0
                ORDER BY total_quantity DESC
                LIMIT 10
                "#
            )
            .bind(coop_id)
            .fetch_all(&pool)
            .await
        }
        crate::models::UserRole::Farmer => {
            sqlx::query_as::<_, TopCrop>(
                r#"
                SELECT 
                    c.id as crop_id,
                    c.name as crop_name,
                    COALESCE(SUM(h.quantity), 0) as total_quantity,
                    c.unit
                FROM crops c
                LEFT JOIN harvests h ON h.crop_id = c.id
                LEFT JOIN farmers f ON h.farmer_id = f.id
                WHERE f.user_id = $1
                GROUP BY c.id, c.name, c.unit
                HAVING COALESCE(SUM(h.quantity), 0) > 0
                ORDER BY total_quantity DESC
                LIMIT 10
                "#
            )
            .bind(user.user_id)
            .fetch_all(&pool)
            .await
        }
        _ => return Err((StatusCode::FORBIDDEN, "Not authorized".to_string())),
    }
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(AnalyticsSummary {
        total_harvests,
        total_sales,
        total_farmers,
        recent_harvests,
        top_crops,
    }))
}

pub async fn get_earnings_by_farmer(
    user: AuthenticatedUser,
    Extension(pool): Extension<PgPool>,
) -> Result<Json<Vec<EarningsByFarmer>>, (StatusCode, String)> {
    let earnings = match user.role {
        crate::models::UserRole::Admin => {
            sqlx::query_as::<_, EarningsByFarmer>(
                r#"
                SELECT 
                    f.id as farmer_id,
                    (f.first_name || ' ' || f.last_name) as farmer_name,
                    COALESCE(SUM(p.amount), 0) as total_earnings,
                    COUNT(p.id) as payment_count
                FROM farmers f
                LEFT JOIN payments p ON p.farmer_id = f.id
                GROUP BY f.id, f.first_name, f.last_name
                ORDER BY total_earnings DESC
                "#
            )
            .fetch_all(&pool)
            .await
        }
        crate::models::UserRole::CoopAdmin => {
            let coop_id = user.coop_id.ok_or((StatusCode::FORBIDDEN, "Cooperative not found".to_string()))?;
            sqlx::query_as::<_, EarningsByFarmer>(
                r#"
                SELECT 
                    f.id as farmer_id,
                    (f.first_name || ' ' || f.last_name) as farmer_name,
                    COALESCE(SUM(p.amount), 0) as total_earnings,
                    COUNT(p.id) as payment_count
                FROM farmers f
                LEFT JOIN payments p ON p.farmer_id = f.id
                WHERE f.coop_id = $1
                GROUP BY f.id, f.first_name, f.last_name
                ORDER BY total_earnings DESC
                "#
            )
            .bind(coop_id)
            .fetch_all(&pool)
            .await
        }
        _ => return Err((StatusCode::FORBIDDEN, "Not authorized".to_string())),
    }
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(earnings))
}

