use laravel::config;
use laravel::db::Builder;
use laravel::model::{Column, MorphTo, MorphType, model, morph};
use laravel::time::Timestamp;
use laravel_sortable::Sortable;

use crate::config::media::MediaConfig;
use crate::enums::content::ImageFacet;
use crate::models::content::{Anime, Artist, Studio};

#[morph]
pub enum ImageableType {
    Anime(Anime),
    Artist(Artist),
    Studio(Studio),
}

#[model(table = "images", hooks)]
pub struct Image {
    #[key]
    #[column("image_id")]
    pub id: u64,
    pub facet: ImageFacet,
    pub path: String,
    pub depth: i64,
    pub imageable_type: Option<MorphType<ImageableType>>,
    pub imageable_id: Option<u64>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[morph_to]
    pub imageable: MorphTo<Option<ImageableType>>,
}

impl Image {
    pub fn link(&self) -> String {
        let config = config();
        let config = config.section::<MediaConfig>();

        format!("{}/{}", config.image_url, self.path)
    }
}

impl Sortable for Image {
    fn order_column() -> Column<Self, i64> {
        Self::depth
    }

    fn build_sort_query(model: &laravel_sortable::SortSubject<'_, Self>) -> Builder<Self> {
        let imageable_type = model.get(Self::imageable_type).copied().unwrap_or_default();
        let imageable_id = model.get(Self::imageable_id).copied().unwrap_or_default();

        Self::query().filter(Self::imageable_type.eq(imageable_type) & Self::imageable_id.eq(imageable_id))
    }
}

laravel_sortable::sortable_hooks!(Image);
