use axum::{Router, http::header, response::IntoResponse};
use super::AppState;
pub fn routes() -> Router<AppState> { Router::new().fallback(not_found) }
async fn not_found(req: axum::extract::Request) -> impl IntoResponse { (axum::http::StatusCode::NOT_FOUND, crate::spa::page(&super::Ctx::from_request(&req))) }
pub(crate) async fn security_txt() -> impl IntoResponse { ([(header::CONTENT_TYPE, "text/plain; charset=utf-8"), (header::CACHE_CONTROL, "public, max-age=3600")], "Contact: security@rustiny.app\nExpires: 2030-01-01T00:00:00Z\nPreferred-Languages: en\n") }
