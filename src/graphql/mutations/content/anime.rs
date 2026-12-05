use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::anime::{SaveAnimeAction, SaveAnimeInput};
use crate::graphql::types::content::anime::Anime;
use crate::models::auth::User;
use crate::models::content::Anime as AnimeModel;
use crate::policies::content::anime::AnimePolicy;

#[derive(Default)]
pub struct AnimeMutation;

#[Object]
impl AnimeMutation {
    async fn save_anime(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveAnimeInput) -> Result<Anime> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = if let Some(id) = id {
            Some(AnimeModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?)
        } else {
            None
        };

        if let Some(anime) = &model {
            user.authorize(AnimePolicy::update, &anime)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(AnimePolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let anime = SaveAnimeAction::save(model, input, &user).await.extend()?;

        Ok(anime.into())
    }

    async fn delete_anime(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let anime = AnimeModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?;

        user.authorize(AnimePolicy::delete, &anime)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveAnimeAction::delete(anime, &user).await.extend()?;

        Ok(true)
    }
}
