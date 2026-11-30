use std::sync::Arc;

use axum::{
    Json,
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{Html, IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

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
    Html(include_str!("index.html")).into_response()
}

pub async fn test(_request: Request) -> Response {
    "hi".into_response()
}

pub async fn dump(State(state): State<AppState>, _request: Request) -> Response {
    match db::dump(&state.pool).await {
        Ok(v) => Json(v).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub struct AuthPayload {
    pub login: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthToken {
    token: String,
}

pub async fn log_in(State(state): State<AppState>, Json(payload): Json<AuthPayload>) -> Response {
    let account = sqlx::query_as::<_, api::db::accounts::Konto>(
        r#"
        SELECT "id", "Osoba", "Login", "PassHash", "Email", "Permisje"
        FROM "Konto"
        WHERE "Login" = $1
        "#,
    )
    .bind(&payload.login)
    .fetch_optional(&state.pool)
    .await;

    let account = match account {
        Ok(Some(a)) => a,
        Ok(None) => return StatusCode::UNAUTHORIZED.into_response(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    if payload.password != account.PassHash {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    let token = state.auth.add_user(auth::AccountId(account.id)).await;
    (StatusCode::OK, Json(AuthToken { token: token.0 })).into_response()
}

pub async fn log_out(State(state): State<AppState>, Json(payload): Json<AuthToken>) -> Response {
    state.auth.drop_token(auth::Token(payload.token)).await;
    StatusCode::OK.into_response()
}

pub async fn permission_layer_wrapper(
    state: AppState,
    request: Request,
    next: Next,
    required: auth::Permissions,
) -> Response {
    let Some(value) = request.headers().get(axum::http::header::AUTHORIZATION) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };

    let Ok(value) = value.to_str() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };

    let Some(value) = value.strip_prefix("Bearer ").filter(|v| !v.is_empty()) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };

    let token = auth::Token(value.to_string());

    if !auth::check_permissions(&state, token, required).await {
        return StatusCode::FORBIDDEN.into_response();
    }

    next.run(request).await
}

pub async fn admin_layer(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let required = auth::Permissions {
        client: 0,
        employee: 1,
        tech_support: 0,
        admin: 1,
    };

    permission_layer_wrapper(state, request, next, required).await
}

pub async fn client_layer(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let required = auth::Permissions {
        client: 1,
        employee: 0,
        tech_support: 0,
        admin: 0,
    };

    permission_layer_wrapper(state, request, next, required).await
}

pub fn auth_layer_builder(
    required: auth::Permissions,
) -> impl AsyncFn(State<AppState>, Request, Next) -> Response {
    async move |state: State<AppState>, request: Request, next: Next| -> Response {
        permission_layer_wrapper(state.0, request, next, required).await
    }
}
