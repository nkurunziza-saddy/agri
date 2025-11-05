use axum::Router;

pub mod auth;
pub mod coops;
pub mod farmers;
pub mod crops;
pub mod harvests;
pub mod sales;
pub mod marketplace;
pub mod analytics;
pub mod ai;
pub mod purchase_requests;
pub mod deliveries;

pub fn create_api_router() -> Router {
    Router::new()
        .nest("/auth", auth::create_router())
        .nest("/coops", coops::create_router())
        .nest("/farmers", farmers::create_router())
        .nest("/crops", crops::create_router())
        .nest("/harvests", harvests::create_router())
        .nest("/sales", sales::create_router())
        .nest("/marketplace", marketplace::create_router())
        .nest("/analytics", analytics::create_router())
        .nest("/ai", ai::create_router())
        .nest("/purchase-requests", purchase_requests::create_router())
        .nest("/deliveries", deliveries::create_router())
}

