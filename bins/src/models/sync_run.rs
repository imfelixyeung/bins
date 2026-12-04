use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum SyncRunState {
    Running,
    Synced,
    Unchanged,
    Failed,
}

#[model]
pub struct SyncRun {
    pub id: i32,
    pub target: String,
    pub source: String,
    pub state: SyncRunState,
    #[default]
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    pub rows: Option<i64>,
    pub message: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
