use laravel::{
    config,
    model::{BelongsTo, model},
    time::Timestamp,
};

use crate::{config::media::MediaConfig, models::content::Video};

#[model(table = "video_scripts")]
pub struct VideoScript {
    #[key]
    #[column("script_id")]
    pub id: u64,
    pub video_id: u64,
    pub path: String,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "video_id")]
    pub video: BelongsTo<Video>,
}

impl VideoScript {
    pub fn link(&self) -> String {
        let config = config();
        let config = config.section::<MediaConfig>();

        format!("{}/{}", config.script_url, self.id)
    }
}
