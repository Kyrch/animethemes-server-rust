use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::artist_member::{SaveArtistMemberAction, SaveArtistMemberInput};
use crate::graphql::types::content::artist_member::ArtistMember;
use crate::models::auth::User;
use crate::models::content::ArtistMember as ArtistMemberModel;
use crate::policies::content::artist::ArtistPolicy;

#[derive(Default)]
pub struct ArtistMemberMutation;

#[Object]
impl ArtistMemberMutation {
    async fn save_artist_member(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveArtistMemberInput,
    ) -> Result<ArtistMember> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = if let Some(id) = id {
            Some(
                ArtistMemberModel::query()
                    .with((ArtistMemberModel::artist, ArtistMemberModel::member))
                    .find(id)
                    .await?
                    .ok_or(AppError::NotFound)
                    .extend()?,
            )
        } else {
            None
        };

        if let Some(artistmember) = &model {
            user.authorize(
                ArtistPolicy::update_member,
                (&artistmember.artist, &artistmember.member),
            )
            .await
            .map_err(AppError::from)
            .extend()?;
        } else {
            user.authorize(ArtistPolicy::attach_member, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let artistmember = SaveArtistMemberAction::save(model, input, &user).await.extend()?;

        Ok(artistmember.into())
    }

    async fn delete_artist_member(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let artistmember = ArtistMemberModel::query()
            .with((ArtistMemberModel::artist, ArtistMemberModel::member))
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(
            ArtistPolicy::detach_member,
            (&artistmember.artist, &artistmember.member),
        )
        .await
        .map_err(AppError::from)
        .extend()?;

        SaveArtistMemberAction::delete(artistmember, &user).await.extend()?;

        Ok(true)
    }
}
