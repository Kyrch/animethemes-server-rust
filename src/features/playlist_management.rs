use laravel::config;
use laravel::feature::flag;

use crate::config::features::FeaturesConfig;

#[flag]
pub fn allow_playlist_management() -> bool {
    config::config().section::<FeaturesConfig>().allow_playlist_management
}
