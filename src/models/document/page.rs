use laravel::db::Condition;
use laravel::model::{BelongsTo, BelongsToMany, HasMany, Relation, model};
use laravel::time::Timestamp;

use crate::enums::document::PageRoleType;
use crate::models::auth::Role;
use crate::models::document::PageRole;

#[model(table = "pages")]
pub struct Page {
    #[key]
    #[column("page_id")]
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub body: String,
    pub previous_id: Option<u64>,
    pub next_id: Option<u64>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to_many(foreign_join_key = "page_id", related_join_key = "role_id")]
    pub roles: BelongsToMany<Role>,

    #[belongs_to(foreign_key = "previous_id")]
    pub previous: BelongsTo<Option<Page>>,

    #[belongs_to(foreign_key = "next_id")]
    pub next: BelongsTo<Option<Page>>,

    #[has_many(foreign_key = "page_id")]
    pub page_roles: HasMany<PageRole>,
}

impl Page {
    pub fn public_pages<'a>(user_roles: impl IntoIterator<Item = &'a Role>) -> Condition {
        let role_ids: Vec<i64> = user_roles.into_iter().map(|role| role.id).collect();

        let viewer = PageRole::r#type.eq(PageRoleType::Viewer);

        !Self::page_roles.exists_where(viewer.clone())
            | Self::page_roles.exists_where(viewer & PageRole::role_id.is_in(role_ids))
    }
}
