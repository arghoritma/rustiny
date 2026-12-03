use axum::response::Html;

use crate::{assets, handler::Ctx};

/// The Svelte application is a static client bundle; request-specific CSRF
/// stays in this tiny server shell so authenticated writes remain protected.
pub fn page(ctx: &Ctx) -> Html<String> {
    Html(format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><meta name=\"csrf-token\" content=\"{}\"><link rel=\"icon\" href=\"{}\"><link rel=\"stylesheet\" href=\"{}\"><script type=\"module\" src=\"{}\"></script></head><body><div id=\"app\"></div></body></html>",
        ctx.csrf, assets::path("favicon.svg"), assets::path("app.css"), assets::path("app.js")
    ))
}
