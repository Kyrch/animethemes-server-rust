use laravel::db::Builder;
use laravel::model::{BelongsTo, Column, model};
use laravel::time::Timestamp;
use laravel_sortable::Sortable;

use crate::models::content::{Artist, Song};

#[model(table = "song_staff", hooks)]
pub struct SongStaff {
    #[key]
    pub id: u64,
    pub alias: Option<String>,
    pub r#as: Option<String>,
    pub member_alias: Option<String>,
    pub member_as: Option<String>,
    pub relevance: i64,
    pub role: String,
    pub artist_id: u64,
    pub member_id: Option<u64>,
    pub song_id: u64,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "artist_id")]
    pub artist: BelongsTo<Artist>,

    #[belongs_to(foreign_key = "member_id")]
    pub member: BelongsTo<Option<Artist>>,

    #[belongs_to(foreign_key = "song_id")]
    pub song: BelongsTo<Song>,
}

impl Sortable for SongStaff {
    fn order_column() -> Column<Self, i64> {
        Self::relevance
    }

    fn build_sort_query(model: &laravel_sortable::SortSubject<'_, Self>) -> Builder<Self> {
        let song_id = model.get(Self::song_id).copied().unwrap_or_default();

        Self::query().filter(Self::song_id.eq(song_id))
    }
}

laravel_sortable::sortable_hooks!(SongStaff);
