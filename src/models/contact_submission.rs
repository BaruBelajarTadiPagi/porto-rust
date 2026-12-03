use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ContactSubmission {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub looking_for: Option<String>,
    pub heard_from: Option<String>,
    pub message: String,
    pub attachment_path: Option<String>,
    pub attachment_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
