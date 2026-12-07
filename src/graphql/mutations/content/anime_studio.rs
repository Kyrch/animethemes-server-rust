use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::anime_studio::{SaveAnimeStudioAction, SaveAnimeStudioInput};
use crate::graphql::types::content::anime_studios::AnimeStudio;
use crate::models::auth::User;
use crate::models::content::AnimeStudio as AnimeStudioModel;
use crate::policies::content::anime::AnimePolicy;

#[derive(Default)]
pub struct AnimeStudioMutation;

#[Object]
impl AnimeStudioMutation {
    async fn save_anime_studio(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveAnimeStudioInput,
    ) -> Result<AnimeStudio> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = if let Some(id) = id {
            Some(
                AnimeStudioModel::query()
                    .with((AnimeStudioModel::anime, AnimeStudioModel::studio))
                    .find(id)
                    .await?
                    .ok_or(AppError::NotFound)
                    .extend()?,
            )
        } else {
            None
        };

        if let Some(animestudio) = &model {
            user.authorize(AnimePolicy::update_studio, (&animestudio.anime, &animestudio.studio))
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(AnimePolicy::attach_studio, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let animestudio = SaveAnimeStudioAction::save(model, input, &user).await.extend()?;

        Ok(animestudio.into())
    }

    async fn delete_anime_studio(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let animestudio = AnimeStudioModel::query()
            .with((AnimeStudioModel::anime, AnimeStudioModel::studio))
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(AnimePolicy::detach_studio, (&animestudio.anime, &animestudio.studio))
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveAnimeStudioAction::delete(animestudio, &user).await.extend()?;

        Ok(true)
    }
}
