use async_graphql::{Context, Error, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::entry::{SaveEntryAction, SaveEntryInput};
use crate::graphql::types::content::entry::Entry;
use crate::models::auth::User;
use crate::models::content::Entry as EntryModel;
use crate::policies::content::entry::EntryPolicy;

#[derive(Default)]
pub struct EntryMutation;

#[Object]
impl EntryMutation {
    async fn save_entry(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveEntryInput) -> Result<Entry> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or_else(|| Error::from(AppError::Unauthenticated))?;

        let model = if let Some(id) = id {
            Some(
                EntryModel::query()
                    .find(id)
                    .await?
                    .ok_or_else(|| Error::from(AppError::NotFound))?,
            )
        } else {
            None
        };

        if let Some(entry) = &model {
            user.authorize(EntryPolicy::update, &entry)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(EntryPolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let entry = SaveEntryAction::save(model, input, &user).await.extend()?;

        Ok(entry.into())
    }

    async fn delete_entry(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or_else(|| Error::from(AppError::Unauthenticated))?;

        let entry = EntryModel::query()
            .find(id)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?;

        user.authorize(EntryPolicy::delete, &entry)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveEntryAction::delete(entry, &user).await.extend()?;

        Ok(true)
    }
}
