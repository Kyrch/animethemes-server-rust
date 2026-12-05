use async_graphql::InputObject;
use laravel::model::create;
use laravel::validation::Validate;

use crate::AppError;
use crate::models::auth::User;
use crate::rules::disposable::NotDisposableEmail;

#[derive(InputObject, Clone, Validate)]
#[graphql(name = "RegisterInput")]
pub struct RegisterParameters {
    #[validate(required, alpha_dash, max_length(35), unique(User::name))]
    pub name: String,

    #[validate(required, max_length(255), email, NotDisposableEmail, unique(User::email))]
    pub email: String,

    #[graphql(secret)]
    #[validate(required, password, confirmed)]
    pub password: String,

    #[graphql(secret)]
    pub password_confirmation: String,

    #[validate(accepted)]
    pub terms: bool,
}

pub struct Register;

impl Register {
    pub async fn register(input: RegisterParameters) -> Result<User, AppError> {
        input.validate().await?;

        let user = create!(User {
            name: input.name,
            email: input.email,
            password: input.password,
        })
        .await?;

        Ok(user)
    }
}
