use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{contact_submissions, newsletter_subscriptions, propose_times};

pub fn routes(route: &mut Router) {
    // The public site is static HTML, so these endpoints accept form posts
    // without a CSRF token.
    route
        .post("/forms/contact", contact_submissions::store)
        .without_middleware::<PreventRequestForgery>();

    route
        .post("/forms/subscribe", newsletter_subscriptions::store)
        .without_middleware::<PreventRequestForgery>();

    route
        .post("/forms/propose-time", propose_times::store)
        .without_middleware::<PreventRequestForgery>();

    route.fallback(async || laravel::abort(404));
}
