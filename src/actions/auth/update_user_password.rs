use async_graphql::InputObject;
use laravel::model::update;
use laravel::validation::Validate;

use crate::AppError;
use crate::models::auth::User;

#[derive(InputObject, Clone, Validate)]
#[graphql(name = "UpdatePasswordInput")]
pub struct UpdateUserPasswordParameters {
    #[graphql(secret)]
    #[validate(required, current_password)]
    pub current_password: String,

    #[graphql(secret)]
    #[validate(required, password, confirmed)]
    pub new_password: String,

    #[graphql(secret)]
    pub new_password_confirmation: String,
}

pub struct UpdateUserPassword;

impl UpdateUserPassword {
    pub async fn update(mut user: User, input: UpdateUserPasswordParameters) -> Result<bool, AppError> {
        input.validate().await?;

        update!(user {
            password: input.new_password,
        })
        .await?;

        Ok(true)
    }
}
