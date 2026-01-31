use async_trait::async_trait;
use domain::{
    models::verse::{RangeVerse, SearchedVerse},
    repositories::VerseRepository,
};

pub struct PgVerseRepository {
    pool: sqlx::PgPool,
}

impl PgVerseRepository {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl VerseRepository for PgVerseRepository {
    async fn get_chapter_count(
        &self,
        translation_id: i32,
        book_id: i16,
    ) -> Result<i16, sqlx::Error> {
        let count: i16 = sqlx::query_scalar(
            "SELECT MAX(chapter) FROM verses WHERE translation_id = $1 AND book_id = $2",
        )
        .bind(translation_id)
        .bind(book_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count)
    }

    async fn get_verse_count(
        &self,
        translation_id: i32,
        book_id: i16,
        chapter: i16,
    ) -> Result<i16, sqlx::Error> {
        let count: i16 = sqlx::query_scalar(
            "SELECT COUNT(1) FROM verses WHERE translation_id = $1 AND book_id = $2 AND chapter = $3",
        )
        .bind(translation_id)
        .bind(book_id)
        .bind(chapter)
        .fetch_one(&self.pool)
        .await?;

        Ok(count)
    }

    async fn get_verse(
        &self,
        translation_id: i32,
        book_id: i16,
        chapter: i16,
        verse: i16,
    ) -> Result<String, sqlx::Error> {
        let text: String = sqlx::query_scalar(
            "SELECT text FROM verses WHERE translation_id = $1 AND book_id = $2 AND chapter = $3 AND verse = $4",
        )
        .bind(translation_id)
        .bind(book_id)
        .bind(chapter)
        .bind(verse)
        .fetch_one(&self.pool)
        .await?;

        Ok(text)
    }

    async fn get_verse_range(
        &self,
        translation_id: i32,
        book_id: i16,
        chapter: i16,
        from_verse: i16,
        to_verse: i16,
    ) -> Result<Vec<RangeVerse>, sqlx::Error> {
        let verses: Vec<RangeVerse> = sqlx::query_as(
            "SELECT verse, text FROM verses WHERE translation_id = $1 AND book_id = $2 AND chapter = $3 AND verse BETWEEN $4 AND $5",
        )
        .bind(translation_id)
        .bind(book_id)
        .bind(chapter)
        .bind(from_verse)
        .bind(to_verse)
        .fetch_all(&self.pool)
        .await?;

        Ok(verses)
    }

    async fn search_verse(
        &self,
        translation_id: i32,
        search_text: String,
    ) -> Result<Vec<SearchedVerse>, sqlx::Error> {
        let verses: Vec<SearchedVerse> = sqlx::query_as(
            r#"SELECT
                book_id,
                bn."name" book_name,
                bn.abbrev book_abbrev,
                v.chapter,
                v.verse,
                v.text
            FROM verses v
            JOIN book_names bn ON bn.book_id = v.book_id AND bn.translation_id = $1
            WHERE v.translation_id = $1 AND v.tsv @@ to_tsquery('simple', $2)
            ORDER BY v.tsv <=> to_tsquery('simple', $2)
            LIMIT 50"#,
        )
        .bind(translation_id)
        .bind(search_text)
        .fetch_all(&self.pool)
        .await?;
    
        Ok(verses)
    }
}
