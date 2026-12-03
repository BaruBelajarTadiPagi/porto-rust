use laravel::config::Section;
use laravel::http::UploadedFile;
use laravel::mail;
use laravel::model::create;
use laravel::prelude::*;

use crate::config::contact::Contact;
use crate::mail::ContactReceived;
use crate::models::ContactSubmission;

#[laravel::input(fills = ContactSubmission)]
#[validate(anyone)]
pub struct NewContactSubmission {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[serde(rename = "looking-for")]
    #[validate(max_length(255))]
    pub looking_for: Option<String>,
    #[serde(rename = "heard-from")]
    #[validate(max_length(255))]
    pub heard_from: Option<String>,
    #[validate(required, max_length(10000))]
    pub message: String,
    #[fill(skip)]
    #[validate(
        extensions("pdf", "doc", "docx", "png", "jpg", "jpeg", "webp", "svg", "zip"),
        max_kilobytes(10240)
    )]
    pub attachment: Option<UploadedFile>,
    #[serde(rename = "bf-extra-field", default)]
    #[fill(skip)]
    pub bf_extra_field: Option<String>,
}

impl NewContactSubmission {
    fn is_spam(&self) -> bool {
        self.bf_extra_field
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
    }
}

pub async fn store(
    contact: Section<Contact>,
    Valid(mut form): Valid<NewContactSubmission>,
) -> laravel::Result<Redirect> {
    if form.is_spam() {
        return Ok(thank_you());
    }

    let (attachment_path, attachment_name) = store_attachment(form.attachment.take()).await?;

    let submission = create!(ContactSubmission {
        attachment_path,
        attachment_name,
        ..form
    })
    .await?;

    mail::to(contact.recipient.as_str())
        .queue(ContactReceived { submission })
        .await?;

    Ok(thank_you())
}

async fn store_attachment(attachment: Option<UploadedFile>) -> laravel::Result<(Option<String>, Option<String>)> {
    match attachment {
        Some(file) => {
            let client_name = file.client_name().to_owned();
            let path = file.store("contact-attachments").await?;

            Ok((Some(path), Some(client_name)))
        }
        None => Ok((None, None)),
    }
}

fn thank_you() -> Redirect {
    Redirect::to("/contact-thank-you/")
}
