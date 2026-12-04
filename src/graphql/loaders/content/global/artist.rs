use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::Artist;

pub struct ArtistLoader {}

impl Loader<u64> for ArtistLoader {
    type Value = Artist;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Artist::query()
            .filter(Artist::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}
