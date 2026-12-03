use axum::{Router, extract::{Path, Query, State}, http::StatusCode, response::IntoResponse, routing::{get, post}};
use serde::{Deserialize, Serialize};
use super::{AppState, Ctx};
use crate::db;

#[derive(Deserialize)] struct TodoForm { title: String }
#[derive(Serialize)] struct ErrorBody { error: &'static str }
pub fn routes() -> Router<AppState> { Router::new().route("/todos", get(page).post(create)).route("/todos/{id}/toggle", post(toggle)).route("/todos/{id}/delete", post(delete)) }
async fn page(State(_): State<AppState>, ctx: Ctx, Query(_): Query<std::collections::HashMap<String, String>>) -> impl IntoResponse { crate::spa::page(&ctx) }
async fn create(State(state): State<AppState>, ctx: Ctx, axum::Form(form): axum::Form<TodoForm>) -> impl IntoResponse {
    let Some(user) = ctx.user else { return StatusCode::UNAUTHORIZED.into_response() };
    if form.title.trim().is_empty() { return (StatusCode::UNPROCESSABLE_ENTITY, axum::Json(ErrorBody { error: "A task needs a title." })).into_response(); }
    let title = form.title.trim().to_owned(); let pool = state.pool.clone();
    match db::blocking(&pool, move |c| db::todos::create(c, user.id, &title)).await { Ok(_) => StatusCode::NO_CONTENT.into_response(), Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response() }
}
async fn toggle(State(state): State<AppState>, ctx: Ctx, Path(id): Path<i64>) -> impl IntoResponse { write(state, ctx, id, db::todos::toggle).await }
async fn delete(State(state): State<AppState>, ctx: Ctx, Path(id): Path<i64>) -> impl IntoResponse { write(state, ctx, id, db::todos::delete).await }
async fn write(state: AppState, ctx: Ctx, id: i64, op: fn(&rusqlite::Connection, i64, i64) -> rusqlite::Result<()>) -> axum::response::Response {
    let Some(user) = ctx.user else { return StatusCode::UNAUTHORIZED.into_response() }; let pool = state.pool.clone();
    match db::blocking(&pool, move |c| op(c, id, user.id)).await { Ok(_) => StatusCode::NO_CONTENT.into_response(), Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response() }
}
