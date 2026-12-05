mod handle_inertia_requests;
mod json_content;
mod rate_limiting;
mod trust_origin;
mod user_agent;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use json_content::require_json_content;
pub use rate_limiting::{CanBypass, rate_limit};
pub use trust_origin::trusted_origin;
pub use user_agent::require_user_agent;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
