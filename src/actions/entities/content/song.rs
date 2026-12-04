use async_graphql::InputObject;
use laravel::validation::Validate;
use serde::Deserialize;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::models::auth::User;
use crate::models::content::Song;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveSongInput")]
pub struct SaveSongInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id))]
    pub title: Option<SongTitleInput>,
}

#[derive(Default, InputObject, Validate, Deserialize)]
#[graphql(name = "SongTitleInput")]
pub struct SongTitleInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id), min_length(1), max_length(255))]
    pub romaji: Option<String>,

    #[validate(required_without(id), min_length(1), max_length(255))]
    pub native: Option<String>,
}

pub struct SaveSongAction;

impl SaveSongAction {
    pub async fn save(song: Option<Song>, mut input: SaveSongInput, _user: &User) -> Result<Song, AppError> {
        input.id = song.as_ref().map(|a| a.id);

        if let Some(title) = input.title.as_mut() {
            title.id = input.id;
        }

        input.validate().await.map_err(AppError::from)?;

        let title = input.title.as_ref();

        let values = Song::create()
            .when_some(title.and_then(|n| n.romaji.as_deref()), |b, v| b.title(v))
            .when_some(title.and_then(|n| n.native.as_deref()), |b, v| b.title_native(v));

        let song = match song {
            Some(song) => Song::update_or_create(Song::id.eq(song.id), values).await?,
            None => values.await?,
        };

        Ok(song)
    }

    pub async fn delete(song: Song, _user: &User) -> Result<(), AppError> {
        song.delete().await?;

        Ok(())
    }
}
