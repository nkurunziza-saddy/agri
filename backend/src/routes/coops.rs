use axum::{
    routing::{get, post, put},
    Router,
};
use crate::handlers::coops;

pub fn create_router() -> Router {
    Router::new()
        .route("/", get(coops::list_coops).post(coops::create_coop))
        .route("/:id", get(coops::get_coop).put(coops::update_coop))
        .route("/:id/members", get(coops::get_coop_members))
}

