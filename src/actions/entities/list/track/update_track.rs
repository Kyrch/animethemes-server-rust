use async_graphql::InputObject;
use laravel::db;
use laravel::model::update;
use laravel::validation::Validate;

use crate::AppError;
use crate::models::content::{Entry, Video};
use crate::models::list::Track;
use crate::traits::sortable::Sortable;

#[derive(InputObject, Validate)]
#[graphql(name = "UpdatePlaylistTrackInput")]
pub struct UpdateTrackActionParameters {
    #[validate(exists(Entry::id))]
    pub entry_id: Option<u64>,

    #[validate(exists(Video::id))]
    pub video_id: Option<u64>,

    #[validate(min_value(1))]
    pub position: Option<i32>,
}

pub struct UpdateTrackAction {}

impl UpdateTrackAction {
    pub async fn update(mut track: Track, input: UpdateTrackActionParameters) -> Result<Track, AppError> {
        input.validate().await?;

        let transaction = db::begin().await?;

        update!(track {
            entry_id: input.entry_id,
            video_id: input.video_id,
        })
        .await?;

        if let Some(position) = input.position {
            track = track.move_to(position).await?;
        }

        transaction.commit().await?;

        Ok(track)
    }
}
