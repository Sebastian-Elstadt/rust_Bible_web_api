use sqlx::{PgPool, postgres::PgPoolOptions};

pub mod repositories;

pub async fn create_database_pool(url: &str) -> PgPool {
    PgPoolOptions::new().connect(url).await.unwrap()
}
