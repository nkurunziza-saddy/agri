use axum::{
    routing::{get, post},
    Router,
};
use crate::handlers::sales;

pub fn create_router() -> Router {
    Router::new()
        .route("/", get(sales::list_sales).post(sales::create_sale))
        .route("/stats", get(sales::get_sale_stats))
}

