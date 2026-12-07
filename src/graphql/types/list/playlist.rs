use async_graphql::{ComplexObject, Context, Error, InputObject, Object, Result, SimpleObject};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::enums::LocalizedEnum;
use crate::enums::list::PlaylistVisibility;
use crate::graphql::enums::sort::list::track_sort::PlaylistTrackSort;
use crate::graphql::loaders::content::global::user::UserLoader;
use crate::graphql::loaders::list::playlist::playlist_tracks::{
    PlaylistTracksLoader, PlaylistTracksLoaderKey, PlaylistTracksLoaderQuery,
};
use crate::graphql::loaders::list::playlist::playlist_tracks_count::PlaylistTracksCountLoader;
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::auth::user::User;
use crate::graphql::types::list::track::PlaylistTrack;
use crate::models::auth::User as UserModel;
use crate::models::list::Playlist as PlaylistModel;
use crate::policies::list::playlist::PlaylistPolicy;
use crate::policies::list::track::PlaylistTrackPolicy;

#[derive(InputObject, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlaylistTracksFilterInput {
    pub entry_id: Option<u64>,
    pub video_id: Option<u64>,
}

/// Represents a list of ordered tracks intended for continuous playback.
///
/// For example, a "/r/anime's Best OPs and EDs of 2022" playlist may contain a collection of tracks allowing the continuous playback of Best OP and ED nominations for the /r/anime Awards.
#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Playlist {
    /// The primary key of the resource
    #[graphql(name = "id")]
    pub hashid: String,
    #[graphql(skip)]
    pub id: u64,
    #[graphql(skip)]
    pub user_id: u64,
    /// The title of the playlist
    pub name: String,
    /// The description of the playlist
    pub description: Option<String>,
    /// The state of who can see the playlist
    pub visibility: PlaylistVisibility,
    /// The localized string value of the visibility field
    pub visibility_localized: String,
    #[graphql(skip)]
    pub model: PlaylistModel,
}

#[ComplexObject]
impl Playlist {
    /// The URL for the playlist page on the website
    async fn site_url(&self, _ctx: &Context<'_>) -> String {
        format!("https://animethemes.moe/playlist/{}", self.hashid)
    }

    async fn tracks_count(&self, ctx: &Context<'_>) -> Result<i32> {
        let loader = ctx.data_unchecked::<SharedDataLoader<PlaylistTracksCountLoader>>();

        let count = loader.load_one(self.id).await?.unwrap_or(0);

        Ok(count as i32)
    }

    async fn tracks_exists(&self, ctx: &Context<'_>) -> Result<bool> {
        let loader = ctx.data_unchecked::<SharedDataLoader<PlaylistTracksCountLoader>>();

        let count = loader.load_one(self.id).await?.unwrap_or(0);

        Ok(count > 0)
    }

    async fn user(&self, ctx: &Context<'_>) -> Result<User> {
        let loader = ctx.data_unchecked::<SharedDataLoader<UserLoader>>();

        Ok(loader
            .load_one(self.user_id)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?
            .into())
    }

    async fn tracks(
        &self,
        ctx: &Context<'_>,
        filter: Option<PlaylistTracksFilterInput>,
        sort: Option<Vec<PlaylistTrackSort>>,
    ) -> Result<Vec<PlaylistTrack>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<PlaylistTracksLoader>>();

        let models = loader
            .load_one(PlaylistTracksLoaderKey {
                key: self.id,
                query: PlaylistTracksLoaderQuery { filter, sort },
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(PlaylistTrack::from).collect())
    }

    async fn permissions(&self, _ctx: &Context<'_>) -> PlaylistPermissions {
        PlaylistPermissions {
            playlist: self.model.clone(),
        }
    }
}

impl From<PlaylistModel> for Playlist {
    fn from(model: PlaylistModel) -> Self {
        Self {
            model: model.clone(),
            hashid: model.hashid.unwrap(),
            id: model.id,
            user_id: model.user_id,
            name: model.name,
            description: model.description,
            visibility: model.visibility,
            visibility_localized: model.visibility.localize().to_string(),
        }
    }
}

struct PlaylistPermissions {
    playlist: PlaylistModel,
}

#[Object]
impl PlaylistPermissions {
    async fn can_update(&self, ctx: &Context<'_>) -> Result<bool> {
        let Some(user) = ctx.data::<Auth<UserModel>>()?.user().await? else {
            return Ok(false);
        };

        Ok(user.can(PlaylistPolicy::update, &self.playlist).await?)
    }

    async fn can_delete(&self, ctx: &Context<'_>) -> Result<bool> {
        let Some(user) = ctx.data::<Auth<UserModel>>()?.user().await? else {
            return Ok(false);
        };

        Ok(user.can(PlaylistPolicy::delete, &self.playlist).await?)
    }

    async fn can_reorder_tracks(&self, ctx: &Context<'_>) -> Result<bool> {
        let Some(user) = ctx.data::<Auth<UserModel>>()?.user().await? else {
            return Ok(false);
        };

        Ok(user.can(PlaylistTrackPolicy::update, &self.playlist).await?)
    }
}
