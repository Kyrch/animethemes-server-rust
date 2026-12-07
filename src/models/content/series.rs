use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::content::Anime;
use crate::models::content::anime_series::AnimeSeriesPivot;
use crate::search::documents::SeriesDocument;

#[model(table = "series", searchable(document = SeriesDocument))]
pub struct Series {
    #[key]
    #[column("series_id")]
    pub id: u64,
    pub slug: String,
    pub title: String,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub anime: BelongsToMany<Anime, AnimeSeriesPivot>,
}
