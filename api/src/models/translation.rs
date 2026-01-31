use serde::Serialize;

#[derive(Serialize)]
pub struct TranslationItem {
    pub id: i32,
    pub name: String,
    pub code: String,
    pub lang: String,
}
