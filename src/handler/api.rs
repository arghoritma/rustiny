use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;

use super::{AppState, Ctx};
use crate::db;

#[derive(Serialize)]
struct Session { email: String }

#[derive(Serialize)]
struct Todo { id: i64, title: String, done: bool }

#[derive(Serialize)]
struct Note { id: i64, title: String, body: String }

pub async fn session(ctx: Ctx) -> impl IntoResponse {
    match ctx.user { Some(user) => (StatusCode::OK, Json(Session { email: user.email })).into_response(), None => StatusCode::UNAUTHORIZED.into_response() }
}

pub async fn todos(State(state): State<AppState>, ctx: Ctx) -> impl IntoResponse {
    let Some(user) = ctx.user else { return StatusCode::UNAUTHORIZED.into_response() };
    let pool = state.pool.clone();
    match db::blocking(&pool, move |c| db::todos::list_page(c, user.id, 100, 0)).await {
        Ok(rows) => Json(rows.into_iter().map(|row| Todo { id: row.id, title: row.title, done: row.done }).collect::<Vec<_>>()).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn notes(State(state): State<AppState>, ctx: Ctx) -> impl IntoResponse {
    let Some(user) = ctx.user else { return StatusCode::UNAUTHORIZED.into_response() };
    let pool = state.pool.clone();
    match db::blocking(&pool, move |c| db::notes::list_page(c, user.id, 100, 0)).await {
        Ok(rows) => Json(rows.into_iter().map(|row| Note { id: row.id, title: row.title, body: row.body }).collect::<Vec<_>>()).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
