use laravel::{
    model::{BelongsTo, join_row, model},
    time::Timestamp,
};

use crate::models::content::Entry;
use crate::models::content::Video;

#[model(table = "entry_video")]
pub struct EntryVideo {
    #[key]
    pub id: u64,
    pub entry_id: u64,
    pub video_id: u64,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "entry_id")]
    pub entry: BelongsTo<Entry>,

    #[belongs_to(foreign_key = "video_id")]
    pub video: BelongsTo<Video>,
}

#[join_row(table = "entry_video")]
pub struct EntryVideoPivot {
    pub entry_id: u64,
    pub studio_id: u64,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,
}
