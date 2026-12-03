use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ProposeTime {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub date: String,
    pub time: String,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
