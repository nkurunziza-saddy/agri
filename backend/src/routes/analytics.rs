use axum::{
    routing::get,
    Router,
};
use crate::handlers::analytics;

pub fn create_router() -> Router {
    Router::new()
        .route("/summary", get(analytics::get_summary))
        .route("/earnings", get(analytics::get_earnings_by_farmer))
}

