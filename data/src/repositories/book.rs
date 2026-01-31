use async_trait::async_trait;
use domain::{
    models::book::{Book, BookWithName},
    repositories::BookRepository,
};

pub struct PgBookRepository {
    pool: sqlx::PgPool,
}

impl PgBookRepository {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl BookRepository for PgBookRepository {
    async fn resolve_id(
        &self,
        identifier: String,
        translation_id: i32,
    ) -> Result<i16, sqlx::Error> {
        if let Ok(id) = identifier.parse::<i16>() {
            return Ok(id);
        }

        let book_id: i16 = sqlx::query_scalar(
            "SELECT book_id FROM book_names WHERE UPPER(abbrev) = UPPER($1) AND translation_id = $2",
        )
        .bind(identifier)
        .bind(translation_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(book_id)
    }

    async fn get_all(&self) -> Result<Vec<Book>, sqlx::Error> {
        let books: Vec<Book> =
            sqlx::query_as("SELECT id, seq, testament FROM books ORDER BY seq ASC")
                .fetch_all(&self.pool)
                .await?;

        Ok(books)
    }

    async fn get_by_translation_id(
        &self,
        translation_id: i32,
    ) -> Result<Vec<BookWithName>, sqlx::Error> {
        let books: Vec<BookWithName> = sqlx::query_as(
            r#"
                SELECT
                    b.id, b.seq, b.testament,
                    bn."name", bn.abbrev
                FROM books b
                JOIN book_names bn ON bn.translation_id = $1 AND b.id = bn.book_id
            "#,
        )
        .bind(translation_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(books)
    }
}
