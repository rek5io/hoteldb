use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use std::sync::Arc;

pub mod api;
pub mod auth;
pub mod db;

#[derive(Clone)]
pub struct AppState {
    pub pool: sqlx::PgPool,
    pub matches: Arc<clap::ArgMatches>,
    pub auth: Arc<auth::Auth>,
}

pub async fn unknown() -> Response {
    StatusCode::NOT_FOUND.into_response()
}

pub async fn home_page() -> Response {
    Html(include_str!("html/index.html")).into_response()
}

pub async fn register_client() -> Response {
    Html(include_str!("html/register_client.html")).into_response()
}
