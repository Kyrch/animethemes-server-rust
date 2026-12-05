use laravel::db::{Builder, Condition};
use laravel::model::{BelongsTo, Column, MorphTo, MorphType, model, morph, update};
use laravel::time::Timestamp;

use crate::models::auth::User;
use crate::models::content::Entry;
use crate::traits::sortable::Sortable;

#[morph]
pub enum FavoriteableType {
    Entry(Entry),
}

#[model(table = "favorites")]
pub struct Favorite {
    #[key]
    pub id: u64,
    pub favoriteable_type: MorphType<FavoriteableType>,
    pub favoriteable_id: u64,
    pub user_id: u64,
    pub position: i32,
    #[default]
    pub created_at: Timestamp,

    #[morph_to]
    pub favoriteable: MorphTo<FavoriteableType>,

    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<User>,
}

impl Sortable for Favorite {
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
        Self::user_id.eq(self.user_id) & Self::favoriteable_type.eq(self.favoriteable_type)
    }

    async fn set_sort_order(&self, position: i32) -> laravel::Result<Self> {
        let mut model = self.clone();

        update!(model { position: position }).await?;

        Ok(model)
    }
}
