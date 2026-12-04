use std::sync::OnceLock;

use hash_ids::HashIds;

use crate::AppError;
use crate::config::hashids::HashidsConfig;

pub mod admin;
pub mod auth;
pub mod content;
pub mod document;
pub mod list;
pub mod user;

pub trait HasHashId {
    fn hashids(&self) -> Vec<u64>;

    fn encode_hashid(&self) -> String {
        static HASHIDS: OnceLock<HashIds> = OnceLock::new();

        let hashids = HASHIDS.get_or_init(|| {
            let config = laravel::config();
            let config = config.section::<HashidsConfig>();

            HashIds::builder().with_salt(config.salt.as_str()).finish()
        });

        hashids.encode(&self.hashids())
    }

    fn update_hashid(&mut self) -> impl Future<Output = Result<(), AppError>> + Send;
}
