use laravel::config;
use laravel::feature::flag;

use crate::config::features::FeaturesConfig;

#[flag]
pub fn allow_discord_notifications() -> bool {
    config::config().section::<FeaturesConfig>().allow_discord_notifications
}
