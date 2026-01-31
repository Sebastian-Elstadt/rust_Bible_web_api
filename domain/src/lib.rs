use std::sync::Arc;

pub mod models;
pub mod repositories;

#[derive(Clone)]
pub struct AppState {
    pub translation_repo: Arc<dyn repositories::TranslationRepository>,
    pub book_repo: Arc<dyn repositories::BookRepository>,
    pub verse_repo: Arc<dyn repositories::VerseRepository>,
}
