use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::series::{SaveSeriesAction, SaveSeriesInput};
use crate::graphql::types::content::series::Series;
use crate::models::auth::User;
use crate::models::content::Series as SeriesModel;
use crate::policies::content::series::SeriesPolicy;

#[derive(Default)]
pub struct SeriesMutation;

#[Object]
impl SeriesMutation {
    async fn save_series(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveSeriesInput) -> Result<Series> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = if let Some(id) = id {
            Some(
                SeriesModel::query()
                    .find(id)
                    .await?
                    .ok_or(AppError::NotFound)
                    .extend()?,
            )
        } else {
            None
        };

        if let Some(series) = &model {
            user.authorize(SeriesPolicy::update, &series)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(SeriesPolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let series = SaveSeriesAction::save(model, input, &user).await.extend()?;

        Ok(series.into())
    }

    async fn delete_series(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let series = SeriesModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(SeriesPolicy::delete, &series)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveSeriesAction::delete(series, &user).await.extend()?;

        Ok(true)
    }
}
