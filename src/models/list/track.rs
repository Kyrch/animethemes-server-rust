use laravel::db::{Builder, Condition};
use laravel::model::{BelongsTo, Column, model, update};
use laravel::time::Timestamp;

use crate::models::HasHashId;
use crate::models::content::{Entry, Video};
use crate::models::list::playlist::Playlist;
use crate::traits::sortable::Sortable;

#[model(table = "playlist_tracks")]
pub struct Track {
    #[key]
    #[column("track_id")]
    pub id: u64,
    pub hashid: Option<String>,
    pub entry_id: Option<u64>,
    pub playlist_id: u64,
    #[default]
    pub position: i32,
    pub video_id: Option<u64>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "playlist_id")]
    pub playlist: BelongsTo<Playlist>,

    #[belongs_to(foreign_key = "entry_id")]
    pub entry: BelongsTo<Option<Entry>>,

    #[belongs_to(foreign_key = "video_id")]
    pub video: BelongsTo<Option<Video>>,
}

impl Sortable for Track {
    fn sort_query() -> Builder<Self> {
        Self::query()
    }

    fn order_column() -> Column<Self, i32> {
        Self::position
    }

    fn current_order(&self) -> i32 {
        self.position
    }

    fn sort_scope(&self) -> Condition {
        Self::playlist_id.eq(self.playlist_id)
    }

    async fn set_sort_order(&self, position: i32) -> laravel::Result<Self> {
        let mut model = self.clone();

        update!(model { position: position }).await?;

        Ok(model)
    }
}

impl HasHashId for Track {
    fn hashids(&self) -> Vec<u64> {
        vec![self.playlist_id, self.id]
    }

    async fn update_hashid(&self) -> laravel::Result<()> {
        Track::query()
            .filter(Track::id.eq(self.id))
            .update()
            .hashid(Some(self.encode_hashid()))
            .await?;

        Ok(())
    }
}
