use serde::Serialize;

pub mod translation;
pub mod verse;

#[derive(Serialize)]
pub struct CountResult {
    pub count: i16
}