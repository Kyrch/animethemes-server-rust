use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::songstaff::{SaveSongStaffAction, SaveSongStaffInput};
use crate::graphql::types::content::song_staff::SongStaff;
use crate::models::auth::User;
use crate::models::content::SongStaff as SongStaffModel;
use crate::policies::content::songstaff::SongStaffPolicy;

#[derive(Default)]
pub struct SongStaffMutation;

#[Object]
impl SongStaffMutation {
    async fn save_song_staff(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveSongStaffInput,
    ) -> Result<SongStaff> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = if let Some(id) = id {
            Some(
                SongStaffModel::query()
                    .find(id)
                    .await?
                    .ok_or(AppError::NotFound)
                    .extend()?,
            )
        } else {
            None
        };

        if let Some(staff) = &model {
            user.authorize(SongStaffPolicy::update, &staff)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(SongStaffPolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let staff = SaveSongStaffAction::save(model, input, &user).await.extend()?;

        Ok(staff.into())
    }

    async fn delete_song_staff(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let staff = SongStaffModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(SongStaffPolicy::delete, &staff)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveSongStaffAction::delete(staff, &user).await.extend()?;

        Ok(true)
    }
}
