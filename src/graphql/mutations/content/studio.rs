use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::studio::{SaveStudioAction, SaveStudioInput};
use crate::graphql::types::content::studio::Studio;
use crate::models::auth::User;
use crate::models::content::Studio as StudioModel;
use crate::policies::content::studio::StudioPolicy;

#[derive(Default)]
pub struct StudioMutation;

#[Object]
impl StudioMutation {
    async fn save_studio(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveStudioInput) -> Result<Studio> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = if let Some(id) = id {
            Some(
                StudioModel::query()
                    .find(id)
                    .await?
                    .ok_or(AppError::NotFound)
                    .extend()?,
            )
        } else {
            None
        };

        if let Some(studio) = &model {
            user.authorize(StudioPolicy::update, &studio)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(StudioPolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let studio = SaveStudioAction::save(model, input, &user).await.extend()?;

        Ok(studio.into())
    }

    async fn delete_studio(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let studio = StudioModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(StudioPolicy::delete, &studio)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveStudioAction::delete(studio, &user).await.extend()?;

        Ok(true)
    }
}
