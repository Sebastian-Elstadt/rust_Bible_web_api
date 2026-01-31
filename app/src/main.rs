use domain::*;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL not set.");
    let db_pool = data::create_database_pool(&db_url).await;

    let app_state = AppState {
        translation_repo: Arc::new(data::repositories::PgTranslationRepository::new(
            db_pool.clone(),
        )),
        book_repo: Arc::new(data::repositories::PgBookRepository::new(db_pool.clone())),
        verse_repo: Arc::new(data::repositories::PgVerseRepository::new(db_pool.clone())),
    };

    api::start(app_state).await;
}
