use std::collections::HashMap;

use async_graphql::dataloader::Loader;
use laravel::db::{Builder, Condition};

use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::list::track_sort::PlaylistTrackSort;
use crate::graphql::loaders::group_by_query;
use crate::graphql::types::list::playlist::PlaylistTracksFilterInput;
use crate::models::list::Track;

pub struct PlaylistTracksLoader {}

#[derive(Clone, Eq, PartialEq, Debug, Hash)]
pub struct PlaylistTracksLoaderQuery {
    pub filter: Option<PlaylistTracksFilterInput>,
    pub sort: Option<Vec<PlaylistTrackSort>>,
}

impl PlaylistTracksLoaderQuery {
    fn condition(&self) -> Condition {
        let mut condition = Track::entry_id.is_not_null() & Track::video_id.is_not_null();

        if let Some(filter) = &self.filter {
            if let Some(entry_id) = filter.entry_id.clone() {
                condition &= Track::entry_id.eq(entry_id);
            }

            if let Some(video_id) = filter.video_id.clone() {
                condition &= Track::video_id.eq(video_id);
            }
        }

        condition
    }

    fn sort(&self, mut query: Builder<Track>) -> Builder<Track> {
        if let Some(sorts) = &self.sort {
            for sort in sorts {
                query = sort.apply_sort(query);
            }
        }

        query
    }
}

#[derive(Clone, Eq, PartialEq, Debug, Hash)]
pub struct PlaylistTracksLoaderKey {
    pub key: u64,
    pub query: PlaylistTracksLoaderQuery,
}

impl Loader<PlaylistTracksLoaderKey> for PlaylistTracksLoader {
    type Value = Vec<Track>;
    type Error = laravel::Error;

    async fn load(
        &self,
        keys: &[PlaylistTracksLoaderKey],
    ) -> Result<HashMap<PlaylistTracksLoaderKey, Self::Value>, Self::Error> {
        let groups = group_by_query(keys, |key| key.query.clone());

        let mut result: HashMap<PlaylistTracksLoaderKey, Self::Value> =
            keys.iter().cloned().map(|key| (key, Vec::new())).collect();

        for (query, group_keys) in groups {
            let ids = group_keys.iter().map(|key| key.key).collect::<Vec<_>>();

            let builder = Track::query()
                .filter(Track::playlist_id.is_in(ids))
                .filter(query.condition());

            let builder = query.sort(builder);

            let models = builder.get().await?;

            let keys_by_id: HashMap<u64, &PlaylistTracksLoaderKey> =
                group_keys.into_iter().map(|key| (key.key, key)).collect();

            for model in models {
                if let Some(key) = keys_by_id.get(&model.playlist_id).copied() {
                    result
                        .get_mut(key)
                        .expect("loader key must exist in result")
                        .push(model);
                }
            }
        }

        Ok(result)
    }
}
