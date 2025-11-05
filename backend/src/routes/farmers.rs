use axum::{
    routing::{get, post, put},
    Router,
};
use crate::handlers::farmers;

pub fn create_router() -> Router {
    Router::new()
        .route("/", get(farmers::list_farmers).post(farmers::create_farmer))
        .route("/:id", get(farmers::get_farmer).put(farmers::update_farmer))
}

