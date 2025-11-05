use axum::{
    routing::get,
    Router,
};
use crate::handlers::marketplace;

pub fn create_router() -> Router {
    Router::new()
        .route("/", get(marketplace::browse_marketplace))
        .route("/coops/:id/listings", get(marketplace::get_coop_listings))
}

