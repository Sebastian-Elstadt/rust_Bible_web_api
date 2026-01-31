use std::collections::HashMap;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
};
use domain::AppState;

mod models;

pub async fn start(app_state: AppState) {
    let router = Router::new()
        .route("/translations", axum::routing::get(get_translations))
        .route(
            "/translations/{t_id}/books",
            axum::routing::get(get_translation_books),
        )
        .route(
            "/translations/{t_id}/books/{b_id}/chapters",
            axum::routing::get(get_translation_book_chapters),
        )
        .route(
            "/translations/{t_id}/books/{b_id}/chapters/{chapter}/verses",
            axum::routing::get(get_translation_book_chapter_verses),
        )
        .route(
            "/translations/{t_id}/books/{b_id}/chapters/{chapter}/verses/{verse}",
            axum::routing::get(get_translation_book_chapter_verse_text),
        )
        .route(
            "/translations/{t_id}/search",
            axum::routing::get(search_verse_text),
        )
        .with_state(app_state);

    println!("Starting at http://0.0.0.0:8000");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
    axum::serve(listener, router).await.unwrap();
}

async fn get_translations(
    State(state): State<AppState>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<models::translation::TranslationItem>>, StatusCode> {
    let mut lang: Option<String> = None;
    if query.contains_key("lang") {
        lang = Some(query.get("lang").unwrap().to_string());
    }

    let translations = state
        .translation_repo
        .get_all(lang)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(
        translations
            .into_iter()
            .map(|t| models::translation::TranslationItem {
                id: t.id,
                name: t.name,
                code: t.code,
                lang: t.lang,
            })
            .collect(),
    ))
}

async fn get_translation_books(
    State(state): State<AppState>,
    Path(t_id): Path<String>,
) -> Result<Json<Vec<domain::models::book::BookWithName>>, StatusCode> {
    let translation_id = state
        .translation_repo
        .resolve_id(t_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let books = state
        .book_repo
        .get_by_translation_id(translation_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(books))
}

async fn get_translation_book_chapters(
    State(state): State<AppState>,
    Path((t_id, b_id)): Path<(String, String)>,
) -> Result<Json<models::CountResult>, StatusCode> {
    let translation_id = state
        .translation_repo
        .resolve_id(t_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let book_id = state
        .book_repo
        .resolve_id(b_id, translation_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let chapter_count = state
        .verse_repo
        .get_chapter_count(translation_id, book_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(models::CountResult {
        count: chapter_count,
    }))
}

async fn get_translation_book_chapter_verses(
    State(state): State<AppState>,
    Path((t_id, b_id, chapter)): Path<(String, String, i16)>,
) -> Result<Json<models::CountResult>, StatusCode> {
    let translation_id = state
        .translation_repo
        .resolve_id(t_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let book_id = state
        .book_repo
        .resolve_id(b_id, translation_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let verse_count = state
        .verse_repo
        .get_verse_count(translation_id, book_id, chapter)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(models::CountResult { count: verse_count }))
}

async fn get_translation_book_chapter_verse_text(
    State(state): State<AppState>,
    Path((t_id, b_id, chapter, verse)): Path<(String, String, i16, String)>,
) -> Result<Json<Vec<models::verse::VerseContent>>, StatusCode> {
    let translation_id = state
        .translation_repo
        .resolve_id(t_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let book_id = state
        .book_repo
        .resolve_id(b_id, translation_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let rx = regex::Regex::new(r"^(?<s>\d+)-(?<e>\d+)$").unwrap();
    if rx.is_match(&verse) {
        if let Some(caps) = rx.captures(&verse) {
            let start: i16 = caps["s"]
                .parse()
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            let end: i16 = caps["e"]
                .parse()
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            let verses = state
                .verse_repo
                .get_verse_range(translation_id, book_id, chapter, start, end)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
                .into_iter()
                .map(|v| models::verse::VerseContent {
                    verse: v.verse,
                    text: v.text,
                })
                .collect();

            return Ok(Json(verses));
        }

        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    let verse: i16 = verse.parse().map_err(|_| StatusCode::BAD_REQUEST)?;

    let verse_text = state
        .verse_repo
        .get_verse(translation_id, book_id, chapter, verse)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(vec![models::verse::VerseContent {
        verse,
        text: verse_text,
    }]))
}

async fn search_verse_text(
    State(state): State<AppState>,
    Path(t_id): Path<String>,
    Query(search_text): Query<String>,
) -> Result<Json<Vec<domain::models::verse::SearchedVerse>>, StatusCode> {
    if search_text.len() < 5 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let translation_id = state
        .translation_repo
        .resolve_id(t_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let verses = state
        .verse_repo
        .search_verse(translation_id, search_text)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(verses))
}
