use axum::{extract::{Extension, Path}, http::StatusCode, response::Json};
use sqlx::PgPool;
use uuid::Uuid;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct MarketplaceListing {
    pub coop_id: Uuid,
    pub coop_name: String,
    pub location: Option<String>,
    pub crop_id: Uuid,
    pub crop_name: String,
    pub available_quantity: f64,
    pub unit: String,
    pub estimated_price: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct CoopListing {
    pub coop_id: Uuid,
    pub coop_name: String,
    pub location: Option<String>,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub listings: Vec<CropListing>,
}

#[derive(Debug, Serialize)]
pub struct CropListing {
    pub crop_id: Uuid,
    pub crop_name: String,
    pub available_quantity: f64,
    pub unit: String,
}

// Public marketplace endpoint - no auth required
pub async fn browse_marketplace(
    Extension(pool): Extension<PgPool>,
) -> Result<Json<Vec<MarketplaceListing>>, (StatusCode, String)> {
    let listings = sqlx::query_as::<_, MarketplaceListing>(
        r#"
        SELECT 
            c.id as coop_id,
            c.name as coop_name,
            c.location,
            crop.id as crop_id,
            crop.name as crop_name,
            COALESCE(SUM(h.quantity), 0) - COALESCE(
                (SELECT SUM(quantity) FROM sales WHERE coop_id = c.id AND crop_id = crop.id), 
                0
            ) as available_quantity,
            crop.unit,
            NULL as estimated_price
        FROM cooperatives c
        JOIN farmers f ON f.coop_id = c.id
        JOIN harvests h ON h.farmer_id = f.id
        JOIN crops crop ON crop.id = h.crop_id
        GROUP BY c.id, c.name, c.location, crop.id, crop.name, crop.unit
        HAVING (COALESCE(SUM(h.quantity), 0) - COALESCE(
            (SELECT SUM(quantity) FROM sales WHERE coop_id = c.id AND crop_id = crop.id), 
            0
        )) > 0
        ORDER BY c.name, crop.name
        "#
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(listings))
}

pub async fn get_coop_listings(
    Extension(pool): Extension<PgPool>,
    Path(coop_id): Path<Uuid>,
) -> Result<Json<CoopListing>, (StatusCode, String)> {
    // Get cooperative info
    let coop: (String, Option<String>, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT name, location, contact_email, contact_phone FROM cooperatives WHERE id = $1"
    )
    .bind(coop_id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .ok_or((StatusCode::NOT_FOUND, "Cooperative not found".to_string()))?;

    // Get available crops
    let crop_listings = sqlx::query_as::<_, CropListing>(
        r#"
        SELECT 
            crop.id as crop_id,
            crop.name as crop_name,
            COALESCE(SUM(h.quantity), 0) - COALESCE(
                (SELECT SUM(quantity) FROM sales WHERE coop_id = $1 AND crop_id = crop.id), 
                0
            ) as available_quantity,
            crop.unit
        FROM crops crop
        JOIN harvests h ON h.crop_id = crop.id
        JOIN farmers f ON f.id = h.farmer_id
        WHERE f.coop_id = $1
        GROUP BY crop.id, crop.name, crop.unit
        HAVING (COALESCE(SUM(h.quantity), 0) - COALESCE(
            (SELECT SUM(quantity) FROM sales WHERE coop_id = $1 AND crop_id = crop.id), 
            0
        )) > 0
        ORDER BY crop.name
        "#
    )
    .bind(coop_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(CoopListing {
        coop_id,
        coop_name: coop.0,
        location: coop.1,
        contact_email: coop.2,
        contact_phone: coop.3,
        listings: crop_listings,
    }))
}

