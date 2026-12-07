use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::Song;

pub struct SongLoader {}

impl Loader<u64> for SongLoader {
    type Value = Song;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Song::query().filter(Song::id.is_in(keys.iter().copied())).get().await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}
