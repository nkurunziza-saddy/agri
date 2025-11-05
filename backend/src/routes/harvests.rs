use axum::{
    routing::{get, post},
    Router,
};
use crate::handlers::harvests;

pub fn create_router() -> Router {
    Router::new()
        .route("/", get(harvests::list_harvests).post(harvests::create_harvest))
        .route("/stats", get(harvests::get_harvest_stats))
}

