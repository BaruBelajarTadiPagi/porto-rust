use laravel::model::create;
use laravel::prelude::*;

use crate::models::ProposeTime;

#[laravel::input(fills = ProposeTime)]
#[validate(anyone)]
pub struct NewProposeTime {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(required, max_length(32))]
    pub date: String,
    #[validate(required, max_length(32))]
    pub time: String,
    #[serde(rename = "bf-extra-field", default)]
    #[fill(skip)]
    pub bf_extra_field: Option<String>,
}

impl NewProposeTime {
    fn is_spam(&self) -> bool {
        self.bf_extra_field
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
    }
}

pub async fn store(Valid(form): Valid<NewProposeTime>) -> laravel::Result<Redirect> {
    if form.is_spam() {
        return Ok(thank_you());
    }

    create!(ProposeTime { ..form }).await?;

    Ok(thank_you())
}

fn thank_you() -> Redirect {
    Redirect::to("/contact-thank-you/")
}
