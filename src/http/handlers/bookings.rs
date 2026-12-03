use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::models::Booking;

#[laravel::input(fills = Booking)]
#[validate(anyone)]
pub struct NewBooking {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(required, max_length(32))]
    pub date: String,
    #[validate(required, max_length(32))]
    pub time: String,
    #[validate(max_length(4000))]
    pub notes: Option<String>,
}

pub async fn store(Valid(form): Valid<NewBooking>) -> laravel::Result<Json<serde_json::Value>> {
    let booking = create!(Booking { ..form }).await?;

    Ok(Json(json!({
        "ok": true,
        "booking": {
            "date": booking.date,
            "time": booking.time,
            "name": booking.name,
        }
    })))
}
