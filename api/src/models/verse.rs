use serde::Serialize;

#[derive(Serialize)]
pub struct VerseContent {
    pub verse: i16,
    pub text: String,
}
