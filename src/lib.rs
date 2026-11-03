use std::sync::Arc;

use axum::{
    Json, extract::{Request, State}, http::StatusCode, middleware::Next, response::{Html, IntoResponse, Response},
};

pub mod api;
pub mod db;

#[derive(Clone)]
pub struct AppState {
    pub pool: sqlx::PgPool,
    pub matches: Arc<clap::ArgMatches>,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AuthLevel {
    None = 0,
    Normal = 1,
}

pub fn require_auth(auth: AuthLevel, request: &Request) -> Result<(), Response> {
    let Some(a): Option<&AuthLevel> = request.extensions().get() else {
        return Err(StatusCode::UNAUTHORIZED.into_response());
    };

    if *a < auth {
        return Err(StatusCode::UNAUTHORIZED.into_response());
    }

    Ok(())
}

pub async fn unknown() -> Response {
    StatusCode::NOT_FOUND.into_response()
}


pub async fn home_page() -> Response {
    Html(include_str!("index.html")).into_response()
}

pub async fn test(_request: Request) -> Response {
    //if let Err(e) = require_auth(AuthLevel::Normal, &request) {
    //    return e;
    //}

    "hi".into_response()
}

pub async fn dump(State(state): State<AppState>, _request: Request) -> Response {
    //if let Err(e) = require_auth(AuthLevel::Normal, &request) {
    //    return e;
    //}

    match db::dump(&state.pool).await {
        Ok(v) => Json(v).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn auth_supplier_layer(
    State(_state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    if let Some(query) = request.uri().query().map(|s| s.to_string()) {
        for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
            if key == "mkey" && value == "12345" {
                request.extensions_mut().insert(AuthLevel::Normal);
            }
        }
    }

    next.run(request).await
}
