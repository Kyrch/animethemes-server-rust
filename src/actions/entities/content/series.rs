use async_graphql::InputObject;
use laravel::validation::Validate;
use serde::Deserialize;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::models::auth::User;
use crate::models::content::Series;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveSeriesInput")]
pub struct SaveSeriesInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id))]
    pub title: Option<SeriesTitleInput>,

    #[validate(required_without(id), min_length(1), max_length(192))]
    pub slug: Option<String>,
}

#[derive(InputObject, Validate, Default, Deserialize)]
#[graphql(name = "SeriesTitleInput")]
pub struct SeriesTitleInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id), min_length(1), max_length(255))]
    pub romaji: Option<String>,
}

pub struct SaveSeriesAction;

impl SaveSeriesAction {
    pub async fn save(series: Option<Series>, mut input: SaveSeriesInput, _user: &User) -> Result<Series, AppError> {
        input.id = series.as_ref().map(|a| a.id);

        if let Some(title) = input.title.as_mut() {
            title.id = input.id;
        }

        input.validate().await.map_err(AppError::from)?;

        let title = input.title.as_ref();

        let values = Series::create()
            .when_some(title.and_then(|n| n.romaji.as_deref()), |b, v| b.title(v))
            .when_some(input.slug, |b, v| b.slug(v));

        let series = match series {
            Some(series) => Series::update_or_create(Series::id.eq(series.id), values).await?,
            None => values.await?,
        };

        Ok(series)
    }

    pub async fn delete(series: Series, _user: &User) -> Result<(), AppError> {
        series.delete().await?;

        Ok(())
    }
}
