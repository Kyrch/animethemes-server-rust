use async_graphql::{Context, Error, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::resource::{SaveResourceAction, SaveResourceInput};
use crate::graphql::types::content::resource::ExternalResource;
use crate::models::auth::User;
use crate::models::content::Resource as ResourceModel;
use crate::policies::content::resource::ResourcePolicy;

#[derive(Default)]
pub struct ResourceMutation;

#[Object]
impl ResourceMutation {
    async fn save_resource(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveResourceInput,
    ) -> Result<ExternalResource> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or_else(|| Error::from(AppError::Unauthenticated))?;

        let model = if let Some(id) = id {
            Some(
                ResourceModel::query()
                    .find(id)
                    .await?
                    .ok_or_else(|| Error::from(AppError::NotFound))?,
            )
        } else {
            None
        };

        if let Some(resource) = &model {
            user.authorize(ResourcePolicy::update, &resource)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(ResourcePolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let resource = SaveResourceAction::save(model, input, &user).await.extend()?;

        Ok(resource.into())
    }

    async fn delete_resource(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or_else(|| Error::from(AppError::Unauthenticated))?;

        let resource = ResourceModel::query()
            .find(id)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?;

        user.authorize(ResourcePolicy::delete, &resource)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveResourceAction::delete(resource, &user).await.extend()?;

        Ok(true)
    }
}
