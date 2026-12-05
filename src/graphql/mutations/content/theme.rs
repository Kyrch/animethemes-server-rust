use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::theme::{SaveThemeAction, SaveThemeInput};
use crate::graphql::types::content::theme::Theme;
use crate::models::auth::User;
use crate::models::content::Theme as ThemeModel;
use crate::policies::content::theme::ThemePolicy;

#[derive(Default)]
pub struct ThemeMutation;

#[Object]
impl ThemeMutation {
    async fn save_theme(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveThemeInput) -> Result<Theme> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = if let Some(id) = id {
            Some(ThemeModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?)
        } else {
            None
        };

        if let Some(theme) = &model {
            user.authorize(ThemePolicy::update, &theme)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(ThemePolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let theme = SaveThemeAction::save(model, input, &user).await.extend()?;

        Ok(theme.into())
    }

    async fn delete_theme(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let theme = ThemeModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?;

        user.authorize(ThemePolicy::delete, &theme)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveThemeAction::delete(theme, &user).await.extend()?;

        Ok(true)
    }
}
