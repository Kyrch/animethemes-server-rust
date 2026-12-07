use async_graphql::{Context, Object, Result, SimpleObject};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::models::auth::{Roles, User};
use crate::policies::has_any_role;
use crate::policies::list::playlist::PlaylistPolicy;

#[derive(SimpleObject)]
pub struct PermissionsResult {
    /// Whether the permission check was successful.
    pub allow: bool,
    /// The reason for the permission check failure, if any.
    pub reason: Option<String>,
}

pub struct Permissions;

#[Object]
impl Permissions {
    async fn can_revalidate_pages(&self, ctx: &Context<'_>) -> Result<bool> {
        let Some(user) = ctx.data::<Auth<User>>()?.user().await? else {
            return Ok(false);
        };

        Ok(has_any_role(&user.roles, &[Roles::Admin]))
    }

    async fn can_create_playlist(&self, ctx: &Context<'_>) -> Result<PermissionsResult> {
        let Some(user) = ctx.data::<Auth<User>>()?.user().await? else {
            return Ok(PermissionsResult {
                allow: false,
                reason: Some(AppError::Unauthenticated.to_string()),
            });
        };

        match user.authorize(PlaylistPolicy::create, ()).await {
            Ok(_) => Ok(PermissionsResult {
                allow: true,
                reason: None,
            }),
            Err(err) => Ok(PermissionsResult {
                allow: false,
                reason: Some(err.to_string()),
            }),
        }
    }
}
