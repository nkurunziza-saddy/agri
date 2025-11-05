use sqlx::PgPool;
use std::sync::Arc;

pub type DbPool = Arc<PgPool>;

