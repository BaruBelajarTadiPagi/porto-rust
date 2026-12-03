use laravel::mail::Mailable;

use crate::models::ContactSubmission;

#[derive(Mailable)]
#[mail(subject = "New contact message")]
pub struct ContactReceived {
    pub submission: ContactSubmission,
}
