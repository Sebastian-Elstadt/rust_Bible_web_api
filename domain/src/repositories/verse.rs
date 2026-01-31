use async_trait::async_trait;

use crate::models;

#[async_trait]
pub trait VerseRepository: Send + Sync + 'static {
    async fn get_chapter_count(
        &self,
        translation_id: i32,
        book_id: i16,
    ) -> Result<i16, sqlx::Error>;

    async fn get_verse_count(
        &self,
        translation_id: i32,
        book_id: i16,
        chapter: i16,
    ) -> Result<i16, sqlx::Error>;

    async fn get_verse(
        &self,
        translation_id: i32,
        book_id: i16,
        chapter: i16,
        verse: i16,
    ) -> Result<String, sqlx::Error>;

    async fn get_verse_range(
        &self,
        translation_id: i32,
        book_id: i16,
        chapter: i16,
        from_verse: i16,
        to_verse: i16,
    ) -> Result<Vec<models::verse::RangeVerse>, sqlx::Error>;

    async fn search_verse(
        &self,
        translation_id: i32,
        search_text: String,
    ) -> Result<Vec<models::verse::SearchedVerse>, sqlx::Error>;
}
