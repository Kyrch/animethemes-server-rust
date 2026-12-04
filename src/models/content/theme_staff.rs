use laravel::{
    model::{BelongsTo, model},
    time::Timestamp,
};

use crate::models::content::{Artist, Theme};

#[model(table = "theme_staff")]
pub struct ThemeStaff {
    #[key]
    pub id: u64,
    pub alias: Option<String>,
    pub relevance: i32,
    pub role: String,
    pub artist_id: u64,
    pub theme_id: u64,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "artist_id")]
    pub artist: BelongsTo<Artist>,

    #[belongs_to(foreign_key = "theme_id")]
    pub theme: BelongsTo<Theme>,
}
