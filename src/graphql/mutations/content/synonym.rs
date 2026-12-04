use async_graphql::{Context, Error, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::synonym::{SaveSynonymAction, SaveSynonymInput};
use crate::graphql::types::content::synonym::Synonym;
use crate::models::auth::User;
use crate::models::content::Synonym as SynonymModel;
use crate::policies::content::synonym::SynonymPolicy;

#[derive(Default)]
pub struct SynonymMutation;

#[Object]
impl SynonymMutation {
    async fn save_synonym(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveSynonymInput) -> Result<Synonym> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or_else(|| Error::from(AppError::Unauthenticated))?;

        let model = if let Some(id) = id {
            Some(
                SynonymModel::query()
                    .find(id)
                    .await?
                    .ok_or_else(|| Error::from(AppError::NotFound))?,
            )
        } else {
            None
        };

        if let Some(synonym) = &model {
            user.authorize(SynonymPolicy::update, &synonym)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(SynonymPolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let synonym = SaveSynonymAction::save(model, input, &user).await.extend()?;

        Ok(synonym.into())
    }

    async fn delete_synonym(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or_else(|| Error::from(AppError::Unauthenticated))?;

        let synonym = SynonymModel::query()
            .find(id)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?;

        user.authorize(SynonymPolicy::delete, &synonym)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveSynonymAction::delete(synonym, &user).await.extend()?;

        Ok(true)
    }
}
