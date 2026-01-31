use serde::Serialize;

#[derive(sqlx::FromRow)]
pub struct Book {
    pub id: i16,
    pub seq: i16,
    pub testament: String,
}

#[derive(sqlx::FromRow)]
pub struct BookName {
    pub translation_id: i32,
    pub book_id: i32,
    pub name: String,
    pub abbrev: String,
}

#[derive(sqlx::FromRow, Serialize)]
pub struct BookWithName {
    pub id: i32,
    pub seq: i16,
    pub testament: String,
    pub name: String,
    pub abbrev: String,
}
