use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct LiveVote {
    pub id: i64,
    pub visitor: String,
    pub framework: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
