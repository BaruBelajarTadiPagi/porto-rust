use laravel::model::create;
use laravel::prelude::*;

use crate::models::NewsletterSubscription;

#[laravel::input(fills = NewsletterSubscription)]
#[validate(anyone)]
pub struct NewNewsletterSubscription {
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[serde(rename = "bf-extra-field", default)]
    #[fill(skip)]
    pub bf_extra_field: Option<String>,
}

impl NewNewsletterSubscription {
    fn is_spam(&self) -> bool {
        self.bf_extra_field
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
    }
}

pub async fn store(Valid(form): Valid<NewNewsletterSubscription>) -> laravel::Result<Redirect> {
    if form.is_spam() {
        return Ok(subscribed());
    }

    let already_subscribed = NewsletterSubscription::query()
        .filter(NewsletterSubscription::email.eq(&form.email))
        .first()
        .await?
        .is_some();

    if !already_subscribed {
        create!(NewsletterSubscription { email: &form.email }).await?;
    }

    Ok(subscribed())
}

fn subscribed() -> Redirect {
    Redirect::to("/subscribed/")
}
