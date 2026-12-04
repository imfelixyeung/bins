use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::DmJob;

#[model]
pub struct DmPremise {
    pub id: i32,
    pub address_room: Option<String>,
    pub address_number: Option<String>,
    pub address_street: Option<String>,
    pub address_locality: Option<String>,
    pub address_city: Option<String>,
    pub address_postcode: Option<String>,
    pub search_postcode: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "premises_id")]
    pub jobs: HasMany<DmJob>,
}
