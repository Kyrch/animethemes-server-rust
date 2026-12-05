use laravel::auth::EmailVerification;
use laravel::prelude::*;

use crate::config::client::ClientConfig;
use crate::models::auth::User;

#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    let config = laravel::config();
    let config = config.section::<ClientConfig>();

    Ok(Redirect::to(config.client_profile_url.clone()))
}
