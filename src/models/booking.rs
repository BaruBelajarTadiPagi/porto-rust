use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Booking {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub date: String,
    pub time: String,
    pub notes: Option<String>,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
