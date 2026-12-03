use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::bookings;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/book", bookings::store);
}
