use laravel::config::filesystems::{Filesystems, LocalDisk, S3Disk};
use laravel::config::{self, Env};

#[config::section]
pub fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    if let Some(disk) = s3_disk(env, "AUDIOS_NYC") {
        filesystems.add_disk("audios_nyc", disk);
    }

    if let Some(disk) = s3_disk(env, "VIDEOS_NYC") {
        filesystems.add_disk("videos_nyc", disk);
    }

    if let Some(disk) = s3_disk(env, "DUMP") {
        filesystems.add_disk("dump", disk);
    }

    if let Some(disk) = s3_disk(env, "SCRIPT") {
        filesystems.add_disk("script", disk);
    }

    if let Some(disk) = s3_disk(env, "IMAGES") {
        filesystems.add_disk("images", disk);
    }

    filesystems.add_disk("local", LocalDisk::new("storage/app"));

    filesystems.add_disk(
        "audios_local",
        LocalDisk::new("public/app/audios").mount("/storage/audios").public(),
    );

    filesystems.add_disk(
        "videos_local",
        LocalDisk::new("public/app/videos").mount("/storage/videos").public(),
    );

    filesystems.add_disk(
        "dumps_local",
        LocalDisk::new("public/app/dumps").mount("/storage/dumps").public(),
    );

    filesystems.add_disk(
        "scripts_local",
        LocalDisk::new("public/app/scripts").mount("/storage/scripts").public(),
    );

    filesystems
}

fn s3_disk(env: &Env, prefix: &str) -> Option<S3Disk> {
    let get = |key: &str| {
        env.get::<String>(&format!("{prefix}_{key}"))
            .filter(|value| !value.trim().is_empty())
    };

    let bucket = get("BUCKET");

    if bucket.is_none() {
        return None;
    }

    let mut disk = S3Disk::new(
        bucket.unwrap_or_default(),
        get("DEFAULT_REGION").expect("Missing S3 region"),
    );

    if let Some(endpoint) = get("ENDPOINT") {
        disk = disk.endpoint(endpoint);
    }

    if let Some(url) = get("URL") {
        disk = disk.public_url(url);
    }

    match (get("ACCESS_KEY_ID"), get("SECRET_ACCESS_KEY")) {
        (Some(key), Some(secret)) => {
            disk = disk.credentials(key, secret);
        }
        (None, None) => {
            // Use the default AWS credential chain.
        }
        _ => panic!("Incomplete S3 credentials for {prefix}"),
    }

    if env.get::<bool>(&format!("{prefix}_PATH_STYLE")).unwrap_or(false) {
        disk = disk.path_style();
    }

    Some(disk)
}
