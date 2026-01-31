pub struct Verse {
    pub translation_id: i32,
    pub book_id: i32,
    pub chapter: i16,
    pub verse: i16,
    pub text: String,
}

#[derive(sqlx::FromRow)]
pub struct RangeVerse {
    pub verse: i16,
    pub text: String
}

#[derive(sqlx::FromRow, serde::Serialize)]
pub struct SearchedVerse {
    pub book_id: i16,
    pub book_name: String,
    pub book_abbrev: String,

    pub chapter: i16,
    pub verse: i16,
    pub text: String
}