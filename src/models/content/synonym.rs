use laravel::{
    model::{MorphTo, MorphType, model, morph},
    time::Timestamp,
};

use crate::models::content::{Anime, Artist};

#[morph]
pub enum SynonymableType {
    Anime(Anime),
    Artist(Artist),
}

#[model(table = "synonyms", morph = "synonym")]
pub struct Synonym {
    #[key]
    #[column("synonym_id")]
    pub id: u64,
    pub language: Option<String>,
    pub synonymable_type: MorphType<SynonymableType>,
    pub synonymable_id: u64,
    pub text: String,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[morph_to]
    pub synonymable: MorphTo<SynonymableType>,
}
