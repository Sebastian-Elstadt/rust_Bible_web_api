use async_trait::async_trait;

use crate::models;

#[async_trait]
pub trait BookRepository: Send + Sync + 'static {
    async fn resolve_id(&self, identifier: String, translation_id: i32) -> Result<i16, sqlx::Error>;
    async fn get_all(&self) -> Result<Vec<models::book::Book>, sqlx::Error>;
    async fn get_by_translation_id(&self, translation_id: i32) -> Result<Vec<models::book::BookWithName>, sqlx::Error>;
}
