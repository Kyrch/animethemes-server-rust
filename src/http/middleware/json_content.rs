use laravel::http::header::CONTENT_TYPE;
use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn require_json_content(request: Request, next: Next) -> laravel::Result<Response> {
    let is_json = request
        .header(CONTENT_TYPE)
        .and_then(|value| value.split(';').next())
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json"));

    if !is_json {
        laravel::abort!(laravel::http::StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    Ok(next.run(request).await)
}
