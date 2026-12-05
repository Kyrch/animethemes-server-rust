use laravel::{
    routing::Params,
    storage::{self, FileResponse},
};

use crate::models::content::VideoScript;

pub async fn show(Params(id): Params<i32>) -> laravel::Result<FileResponse> {
    let script = VideoScript::query().find_or_fail(id).await?;

    Ok(storage::disk("scripts")?.download(script.path.as_str())?)
}
