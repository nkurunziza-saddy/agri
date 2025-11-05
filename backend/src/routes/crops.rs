use axum::{
    routing::{get, post},
    Router,
};
use crate::handlers::crops;

pub fn create_router() -> Router {
    Router::new()
        .route("/", get(crops::list_crops).post(crops::create_crop))
}

