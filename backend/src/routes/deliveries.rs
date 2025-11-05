use axum::{
    routing::{get, post, put},
    Router,
};
use crate::handlers::deliveries;

pub fn create_router() -> Router {
    Router::new()
        .route("/", get(deliveries::list_deliveries).post(deliveries::create_delivery))
        .route("/:id", put(deliveries::update_delivery))
}

