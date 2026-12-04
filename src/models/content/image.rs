use laravel::config;
use laravel::db::{Builder, Condition};
use laravel::model::{Column, MorphTo, MorphType, model, morph, update};
use laravel::time::Timestamp;

use crate::config::media::MediaConfig;
use crate::enums::content::ImageFacet;
use crate::models::content::{Anime, Artist, Studio};
use crate::traits::sortable::Sortable;

#[morph]
pub enum ImageableType {
    Anime(Anime),
    Artist(Artist),
    Studio(Studio),
}

#[model(table = "images")]
pub struct Image {
    #[key]
    #[column("image_id")]
    pub id: u64,
    pub facet: ImageFacet,
    pub path: String,
    pub depth: i32,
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
    fn sort_query() -> Builder<Self> {
        Self::query()
    }

    fn order_column() -> Column<Self, i32> {
        Self::depth
    }

    fn current_order(&self) -> i32 {
        self.depth
    }

    fn sort_scope(&self) -> Condition {
        Self::imageable_id.eq(self.imageable_id) & Self::imageable_type.eq(self.imageable_type)
    }

    async fn set_sort_order(&self, position: i32) -> laravel::Result<Self> {
        let mut model = self.clone();

        update!(model { depth: position }).await?;

        Ok(model)
    }
}
