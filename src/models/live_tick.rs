use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct LiveTick {
    pub id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
