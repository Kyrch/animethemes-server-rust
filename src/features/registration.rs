use laravel::{config, feature::flag};

use crate::config::features::FeaturesConfig;

#[flag]
pub fn allow_registration() -> bool {
    config::config().section::<FeaturesConfig>().allow_registration
}
