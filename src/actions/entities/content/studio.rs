use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::models::auth::User;
use crate::models::content::Studio;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveStudioInput")]
pub struct SaveStudioInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id), min_length(1), max_length(192))]
    pub name: Option<String>,

    #[validate(required_without(id), min_length(1), max_length(192))]
    pub slug: Option<String>,
}

pub struct SaveStudioAction;

impl SaveStudioAction {
    pub async fn save(studio: Option<Studio>, mut input: SaveStudioInput, _user: &User) -> Result<Studio, AppError> {
        input.id = studio.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = Studio::create()
            .when_some(input.name, |b, v| b.name(v))
            .when_some(input.slug, |b, v| b.slug(v));

        let studio = match studio {
            Some(studio) => Studio::update_or_create(Studio::id.eq(studio.id), values).await?,
            None => values.await?,
        };

        Ok(studio)
    }

    pub async fn delete(studio: Studio, _user: &User) -> Result<(), AppError> {
        studio.delete().await?;

        Ok(())
    }
}
