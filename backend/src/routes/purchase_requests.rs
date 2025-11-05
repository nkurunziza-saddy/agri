use axum::{
    routing::{get, post, put},
    Router,
};
use crate::handlers::purchase_requests;

pub fn create_router() -> Router {
    Router::new()
        .route("/", get(purchase_requests::list_purchase_requests).post(purchase_requests::create_purchase_request))
        .route("/:id", put(purchase_requests::update_purchase_request))
}

