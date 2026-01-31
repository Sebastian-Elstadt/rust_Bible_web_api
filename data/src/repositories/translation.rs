use async_trait::async_trait;
use domain::{models::translation::Translation, repositories::TranslationRepository};

pub struct PgTranslationRepository {
    pool: sqlx::PgPool,
}

impl PgTranslationRepository {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TranslationRepository for PgTranslationRepository {
    async fn get_all(&self, lang: Option<String>) -> Result<Vec<Translation>, sqlx::Error> {
        let translations: Vec<Translation> = sqlx::query_as("SELECT id, \"name\", code, lang, created FROM translations WHERE lang = COALESCE($1, lang) ORDER BY \"name\" ASC")
            .bind(lang)
            .fetch_all(&self.pool)
            .await?;

        Ok(translations)
    }

    async fn resolve_id(&self, identifier: String) -> Result<i32, sqlx::Error> {
        if let Ok(id) = identifier.parse::<i32>() {
            return Ok(id);
        }

        let translation_id: i32 = sqlx::query_scalar("SELECT id FROM translations WHERE code = $1")
            .bind(identifier)
            .fetch_one(&self.pool)
            .await?;

        Ok(translation_id)
    }
}
