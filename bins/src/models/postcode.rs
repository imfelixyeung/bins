use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Postcode {
    pub id: String,
    pub latitude: f64,
    pub longitude: f64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
