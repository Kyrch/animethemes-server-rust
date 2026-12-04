use async_graphql::{Context, Error, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::song::{SaveSongAction, SaveSongInput};
use crate::graphql::types::content::song::Song;
use crate::models::auth::User;
use crate::models::content::Song as SongModel;
use crate::policies::content::song::SongPolicy;

#[derive(Default)]
pub struct SongMutation;

#[Object]
impl SongMutation {
    async fn save_song(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveSongInput) -> Result<Song> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or_else(|| Error::from(AppError::Unauthenticated))?;

        let model = if let Some(id) = id {
            Some(
                SongModel::query()
                    .find(id)
                    .await?
                    .ok_or_else(|| Error::from(AppError::NotFound))?,
            )
        } else {
            None
        };

        if let Some(song) = &model {
            user.authorize(SongPolicy::update, &song)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(SongPolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let song = SaveSongAction::save(model, input, &user).await.extend()?;

        Ok(song.into())
    }

    async fn delete_song(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or_else(|| Error::from(AppError::Unauthenticated))?;

        let song = SongModel::query()
            .find(id)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?;

        user.authorize(SongPolicy::delete, &song)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveSongAction::delete(song, &user).await.extend()?;

        Ok(true)
    }
}
