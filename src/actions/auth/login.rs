use async_graphql::InputObject;
use laravel::auth::Auth;
use laravel::hash::Password;

use crate::AppError;
use crate::models::auth::User;

#[derive(InputObject, Clone)]
#[graphql(name = "LoginInput")]
pub struct LoginInput {
    pub email: String,

    #[graphql(secret)]
    pub password: String,
}

pub struct LoginAction;

impl LoginAction {
    pub async fn login(auth: &Auth<User>, input: LoginInput) -> Result<User, AppError> {
        let password = Password::from(input.password);

        auth.validate(&input.email, &password)
            .await?
            .ok_or(AppError::Unauthorized)
    }
}
