use laravel::feature;
use laravel::queue::{Queueable, job};
use serenity::all::{ChannelId, Http};

use crate::config::services::Services;
use crate::features;

#[derive(Queueable)]
pub struct SendDiscordNotificationJob {
    pub channel_id: u64,
    pub message: serde_json::Value,
}

#[job(
    queue = "discord",
    backoff = 60.seconds(),
    retry_for = 15.minutes(),
)]
impl SendDiscordNotificationJob {
    async fn handle(self) -> laravel::Result<()> {
        if !feature::active(features::allow_discord_notifications).await? {
            return Ok(());
        }

        let config = laravel::config();
        let config = config.section::<Services>();

        let Some(discord_token) = config.discord_token.clone() else {
            return Ok(());
        };

        let http = Http::new(&discord_token);

        http.send_message(ChannelId::new(self.channel_id), Vec::new(), &self.message)
            .await?;

        Ok(())
    }
}
