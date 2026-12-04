use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Etag {
    pub id: i32,
    pub url: String,
    pub etag: Option<String>,
    pub modified_at: Option<Timestamp>,
    #[default]
    pub checked_at: Timestamp,
    pub size: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
