use laravel::config;
use laravel::feature::flag;

use crate::config::features::FeaturesConfig;

#[flag]
pub fn allow_video_streams() -> bool {
    config::config().section::<FeaturesConfig>().allow_video_streams
}
