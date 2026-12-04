use async_graphql::{Context, Error, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::artist::{SaveArtistAction, SaveArtistInput};
use crate::graphql::types::content::artist::Artist;
use crate::models::auth::User;
use crate::models::content::Artist as ArtistModel;
use crate::policies::content::artist::ArtistPolicy;

#[derive(Default)]
pub struct ArtistMutation;

#[Object]
impl ArtistMutation {
    async fn save_artist(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveArtistInput) -> Result<Artist> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or_else(|| Error::from(AppError::Unauthenticated))?;

        let model = if let Some(id) = id {
            Some(
                ArtistModel::query()
                    .find(id)
                    .await?
                    .ok_or_else(|| Error::from(AppError::NotFound))?,
            )
        } else {
            None
        };

        if let Some(artist) = &model {
            user.authorize(ArtistPolicy::update, &artist)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(ArtistPolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let artist = SaveArtistAction::save(model, input, &user).await.extend()?;

        Ok(artist.into())
    }

    async fn delete_artist(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or_else(|| Error::from(AppError::Unauthenticated))?;

        let artist = ArtistModel::query()
            .find(id)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?;

        user.authorize(ArtistPolicy::delete, &artist)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveArtistAction::delete(artist, &user).await.extend()?;

        Ok(true)
    }
}
