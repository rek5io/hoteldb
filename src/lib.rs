use std::sync::Arc;

use axum::{
    Json,
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::{Html, IntoResponse, Response},
};
use serde::Deserialize;

pub mod api;
pub mod auth;
pub mod db;

#[derive(Clone)]
pub struct AppState {
    pub pool: sqlx::PgPool,
    pub matches: Arc<clap::ArgMatches>,
    pub auth: Arc<auth::Auth>,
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

pub async fn auth(State(state): State<AppState>, Json(payload): Json<AuthPayload>) -> Response {
    let account = sqlx::query_as::<_, api::accounts::Konto>(
        r#"
        SELECT "id", "Login", "PassHash", "Email", "Permisje"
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

    let Some(password) = account.PassHash else {
        return StatusCode::UNAUTHORIZED.into_response();
    };

    if payload.password != password {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    let mut token;

    loop {
        let bytes: [u8; 32] = rand::random();
        token = auth::Token(hex::encode(bytes));

        if !state.auth.has_token(&token).await {
            break;
        }
    }

    state
        .auth
        .add_user(token.clone(), auth::AccountId(account.id))
        .await;

    let mut response = StatusCode::OK.into_response();

    let cookie = format!(
        "session={}; HttpOnly; SameSite=Lax; Path=/; Max-Age=3600; Secure",
        token.0
    );

    response
        .headers_mut()
        .insert(header::SET_COOKIE, HeaderValue::from_str(&cookie).unwrap());

    response
}

pub async fn check_permissions(
    state: &AppState,
    token: auth::Token,
    required: auth::Permissions,
) -> bool {
    let Some(account_id) = state.auth.get_account(token).await else {
        return false;
    };

    let Ok(account) = api::accounts::load_one(&state.pool, account_id.0).await else {
        return false;
    };

    let Some(id) = account.Permisje else {
        return false;
    };

    let Ok(permissions) = api::permissions::load_one(&state.pool, id).await else {
        return false;
    };

    let actual = auth::Permissions {
        client: permissions.Klient.unwrap_or(0),
        employee: permissions.Pracownik.unwrap_or(0),
        tech_support: permissions.ObslugaTechniczna.unwrap_or(0),
        admin: permissions.Administacja.unwrap_or(0),
    };

    actual.client >= required.client
        && actual.employee >= required.employee
        && actual.tech_support >= required.tech_support
        && actual.admin >= required.admin
}

pub async fn permission_layer_wrapper(
    state: AppState,
    request: Request,
    next: Next,
    required: auth::Permissions,
) -> Response {
    let cookie_header = match request.headers().get(axum::http::header::COOKIE) {
        Some(cookie) => cookie,
        None => return StatusCode::UNAUTHORIZED.into_response(),
    };

    let cookie_header = match cookie_header.to_str() {
        Ok(value) => value,
        Err(_) => return StatusCode::UNAUTHORIZED.into_response(),
    };

    let token = cookie_header
        .split(';')
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find(|(name, _)| *name == "session")
        .map(|(_, value)| auth::Token(value.to_string()));

    let token = match token {
        Some(token) => token,
        None => return StatusCode::UNAUTHORIZED.into_response(),
    };

    if !check_permissions(&state, token, required).await {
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
