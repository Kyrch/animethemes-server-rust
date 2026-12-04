use crate::{
    enums::document::PageRoleType,
    models::{auth::Role, document::Page},
};
use laravel::{
    model::{BelongsTo, model},
    time::Timestamp,
};

#[model(table = "page_roles")]
pub struct PageRole {
    #[key]
    pub page_id: u64,
    //#[key]
    pub role_id: i64,
    pub r#type: PageRoleType,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "page_id")]
    pub page: BelongsTo<Page>,

    #[belongs_to(foreign_key = "role_id")]
    pub role: BelongsTo<Role>,
}
