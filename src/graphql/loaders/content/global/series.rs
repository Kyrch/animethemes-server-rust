use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::Series;

pub struct SeriesLoader {}

impl Loader<u64> for SeriesLoader {
    type Value = Series;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Series::query()
            .filter(Series::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}
