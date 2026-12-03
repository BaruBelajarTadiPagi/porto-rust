use laravel::http::client::Attachment;
use laravel::mail;
use laravel::storage;
use laravel::testing::prelude::*;

use app::mail::ContactReceived;

#[laravel::test]
async fn contact_submissions_are_stored_and_emailed(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let mail = mail::fake();

    app.post("/forms/contact")
        .form([
            ("name", "Jane Doe"),
            ("email", "jane@example.com"),
            ("looking-for", "Squarespace website"),
            ("heard-from", "Google"),
            ("message", "I would like a new website."),
        ])
        .attach("attachment", Attachment::fake("brief.pdf", 20))
        .await
        .assert_redirect_to("/contact-thank-you/");

    app.assert_database_has(
        "contact_submissions",
        json!({
            "name": "Jane Doe",
            "email": "jane@example.com",
            "looking_for": "Squarespace website",
            "heard_from": "Google",
            "message": "I would like a new website.",
        }),
    )
    .await;

    mail.assert_queued::<ContactReceived>();

    Ok(())
}

#[laravel::test]
async fn newsletter_subscriptions_are_stored(app: Application) -> laravel::Result<()> {
    app.post("/forms/subscribe")
        .form([("email", "reader@example.com")])
        .await
        .assert_redirect_to("/subscribed/");

    app.assert_database_has("newsletter_subscriptions", json!({ "email": "reader@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn propose_time_requests_are_stored(app: Application) -> laravel::Result<()> {
    app.post("/forms/propose-time")
        .form([
            ("name", "Alex"),
            ("email", "alex@example.com"),
            ("date", "2026-12-15"),
            ("time", "14:30"),
        ])
        .await
        .assert_redirect_to("/contact-thank-you/");

    app.assert_database_has(
        "propose_times",
        json!({
            "name": "Alex",
            "email": "alex@example.com",
            "date": "2026-12-15",
            "time": "14:30",
            "status": "requested",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn bookings_can_be_requested_through_the_api(app: Application) -> laravel::Result<()> {
    app.post("/api/book")
        .json(json!({
            "name": "Sam",
            "email": "sam@example.com",
            "date": "2026-12-20",
            "time": "10:00",
            "notes": "Intro call",
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "ok": true, "booking": { "name": "Sam" } }));

    app.assert_database_has(
        "bookings",
        json!({
            "name": "Sam",
            "email": "sam@example.com",
            "notes": "Intro call",
            "status": "requested",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn bookings_require_the_essential_details(app: Application) {
    app.post("/api/book")
        .json(json!({ "name": "Sam" }))
        .await
        .assert_invalid(&["email", "date", "time"]);
}
