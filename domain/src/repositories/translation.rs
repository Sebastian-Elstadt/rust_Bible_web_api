use async_trait::async_trait;

use crate::models;

#[async_trait]
pub trait TranslationRepository: Send + Sync + 'static {
    async fn get_all(
        &self,
        lang: Option<String>,
    ) -> Result<Vec<models::translation::Translation>, sqlx::Error>;

    async fn resolve_id(&self, identifier: String) -> Result<i32, sqlx::Error>;
}
