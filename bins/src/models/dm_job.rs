use laravel::model::{BelongsTo, model};
use laravel::time::civil::Date;

use crate::models::DmPremise;

#[model]
pub struct DmJob {
    pub id: i32,
    pub premises_id: i32,
    pub bin: String,
    pub date: Date,

    #[belongs_to(foreign_key = "premises_id")]
    pub premise: BelongsTo<DmPremise>,
}
