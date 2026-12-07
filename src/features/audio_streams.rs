use laravel::config;
use laravel::feature::flag;

use crate::config::features::FeaturesConfig;

#[flag]
pub fn allow_audio_streams() -> bool {
    config::config().section::<FeaturesConfig>().allow_audio_streams
}
