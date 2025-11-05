use axum::{
    routing::{get, post},
    Router,
};
use crate::handlers::auth;

pub fn create_router() -> Router {
    Router::new()
        .route("/register", post(auth::register))
        .route("/login", post(auth::login))
        .route("/me", get(auth::me))
        .route("/refresh", post(auth::refresh))
}

