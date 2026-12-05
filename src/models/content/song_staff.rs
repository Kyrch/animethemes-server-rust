use laravel::db::{Builder, Condition};
use laravel::model::{BelongsTo, Column, model, update};
use laravel::time::Timestamp;

use crate::models::content::{Artist, Song};
use crate::traits::sortable::Sortable;

#[model(table = "song_staff")]
pub struct SongStaff {
    #[key]
    pub id: u64,
    pub alias: Option<String>,
    pub r#as: Option<String>,
    pub member_alias: Option<String>,
    pub member_as: Option<String>,
    pub relevance: i32,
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
    fn sort_query() -> Builder<Self> {
        Self::query()
    }

    fn order_column() -> Column<Self, i32> {
        Self::relevance
    }

    fn current_order(&self) -> i32 {
        self.relevance
    }

    fn sort_scope(&self) -> Condition {
        Self::song_id.eq(self.song_id)
    }

    async fn set_sort_order(&self, position: i32) -> laravel::Result<Self> {
        let mut model = self.clone();

        update!(model { relevance: position }).await?;

        Ok(model)
    }
}
