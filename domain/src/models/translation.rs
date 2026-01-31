use sqlx::types::chrono::{DateTime, Utc};

#[derive(sqlx::FromRow)]
pub struct Translation {
    pub id: i32,
    pub name: String,
    pub code: String,
    pub lang: String,
    pub created: DateTime<Utc>,
}
