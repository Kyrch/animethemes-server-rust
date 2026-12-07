use laravel::config;
use laravel::feature::flag;

use crate::config::features::FeaturesConfig;

#[flag]
pub fn allow_script_downloading() -> bool {
    config::config().section::<FeaturesConfig>().allow_script_downloading
}
