use axum::{Router, extract::{Path, Query, State}, http::StatusCode, response::IntoResponse, routing::{get, post}};
use serde::{Deserialize, Serialize};
use super::{AppState, Ctx};
use crate::db;

#[derive(Deserialize)] struct NoteForm { title: String, #[serde(default)] body: String }
#[derive(Serialize)] struct ErrorBody { error: &'static str }
pub fn routes() -> Router<AppState> { Router::new().route("/notes", get(page).post(create)).route("/notes/{id}/edit", get(edit)).route("/notes/{id}", post(update)).route("/notes/{id}/delete", post(delete)) }
async fn page(State(_): State<AppState>, ctx: Ctx, Query(_): Query<std::collections::HashMap<String,String>>) -> impl IntoResponse { crate::spa::page(&ctx) }
async fn edit(State(_): State<AppState>, ctx: Ctx, Path(_): Path<i64>) -> impl IntoResponse { crate::spa::page(&ctx) }
async fn create(State(state): State<AppState>, ctx: Ctx, axum::Form(form): axum::Form<NoteForm>) -> impl IntoResponse {
    let Some(user) = ctx.user else { return StatusCode::UNAUTHORIZED.into_response() };
    if form.title.trim().is_empty() { return (StatusCode::UNPROCESSABLE_ENTITY, axum::Json(ErrorBody { error: "A note needs a title." })).into_response(); }
    let title=form.title.trim().to_owned(); let pool=state.pool.clone(); match db::blocking(&pool, move |c| db::notes::create(c,user.id,&title,&form.body)).await { Ok(_) => StatusCode::NO_CONTENT.into_response(), Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response() }
}
async fn update(State(state): State<AppState>, ctx: Ctx, Path(id): Path<i64>, axum::Form(form): axum::Form<NoteForm>) -> impl IntoResponse {
    let Some(user)=ctx.user else { return StatusCode::UNAUTHORIZED.into_response() }; if form.title.trim().is_empty() { return (StatusCode::UNPROCESSABLE_ENTITY,axum::Json(ErrorBody{error:"A note needs a title."})).into_response() }; let title=form.title.trim().to_owned(); let pool=state.pool.clone(); match db::blocking(&pool,move|c|db::notes::update(c,id,user.id,&title,&form.body)).await { Ok(_)=>StatusCode::NO_CONTENT.into_response(),Err(_)=>StatusCode::INTERNAL_SERVER_ERROR.into_response() }
}
async fn delete(State(state): State<AppState>,ctx: Ctx,Path(id): Path<i64>)->impl IntoResponse { let Some(user)=ctx.user else{return StatusCode::UNAUTHORIZED.into_response()};let pool=state.pool.clone();match db::blocking(&pool,move|c|db::notes::delete(c,id,user.id)).await{Ok(_)=>StatusCode::NO_CONTENT.into_response(),Err(_)=>StatusCode::INTERNAL_SERVER_ERROR.into_response()} }
