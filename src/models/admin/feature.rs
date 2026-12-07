use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "feature_flags")]
pub struct Feature {
    #[key]
    pub id: u64,
    pub name: String,
    pub scope_type: String,
    pub scope_id: Option<u64>,
    pub value: String,
    #[serde(default)]
    #[default]
    pub created_at: Timestamp,
    #[serde(default)]
    #[default]
    pub updated_at: Timestamp,
}
