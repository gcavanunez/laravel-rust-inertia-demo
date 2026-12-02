use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct LiveReaction {
    pub id: i64,
    pub visitor: String,
    pub reaction: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
