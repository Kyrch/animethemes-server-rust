use laravel::auth::Passwords;

use crate::{AppError, models::auth::User};

pub struct ForgotPassword;

impl ForgotPassword {
    pub async fn send_reset_password_email(passwords: &Passwords<User>, email: String) -> Result<(), AppError> {
        passwords.send_reset_link(&email).await?;

        Ok(())
    }
}
