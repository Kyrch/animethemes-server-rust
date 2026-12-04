use async_graphql::InputObject;
use laravel::time::Timestamp;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::models::auth::User;
use crate::rules::disposable::NotDisposableEmail;

#[derive(InputObject, Clone, Validate)]
#[graphql(name = "UpdateUserInformationInput")]
pub struct UpdateUserInformationInput {
    #[validate(min_length(1), max_length(35), alpha_dash, unique(User::name, ignore = user))]
    pub name: Option<String>,

    #[validate(min_length(1), max_length(255), email, NotDisposableEmail, unique(User::email, ignore = user))]
    pub email: Option<String>,
}

pub struct UpdateUserInformation;

impl UpdateUserInformation {
    pub async fn update(_auth_user: User, mut user: User, input: UpdateUserInformationInput) -> Result<bool, AppError> {
        input.validate().await?;

        let name = input.name.filter(|v| v != &user.name);
        let email = input.email.filter(|v| v != &user.email);

        user.update()
            .when_some(name, |b, v| b.name(v))
            .when_some(email, |b, v| b.email(v).email_verified_at(None::<Timestamp>))
            .await?;

        Ok(true)
    }
}
