use laravel::config::{self};

#[derive(Clone, Debug, config::Section)]
pub struct MediaConfig {
    #[env("AUDIO_PATH")]
    pub audio_path: Option<String>,

    #[env("AUDIO_URL")]
    pub audio_url: Option<String>,

    #[env("AUDIO_NGINX_REDIRECT", required)]
    pub audio_nginx_redirect: String,

    #[env("VIDEO_PATH")]
    pub video_path: Option<String>,

    #[env("VIDEO_URL")]
    pub video_url: Option<String>,

    #[env("VIDEO_NGINX_REDIRECT", required)]
    pub video_nginx_redirect: String,

    #[env("IMAGE_URL", required)]
    pub image_url: String,

    #[env("SCRIPT_PATH")]
    pub script_path: Option<String>,

    #[env("SCRIPT_URL")]
    pub script_url: Option<String>,
}
