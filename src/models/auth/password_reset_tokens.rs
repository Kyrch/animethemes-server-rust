use laravel::{model::model, time::Timestamp};

#[model(table = "password_reset_tokens_rust")]
pub struct PasswordResetToken {
    #[key]
    pub email: String,
    pub token: String,
    #[default]
    pub created_at: Timestamp,
}
