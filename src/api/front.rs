use crate::AppState;
use crate::auth;
use axum::middleware;
use axum::routing::get;
use axum::routing::post;
use axum::{
    Json, Router,
    extract::{Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

pub fn router(state: AppState) -> Router<AppState> {
    Router::new()
        .merge(
            Router::new()
                .route("/dump", get(dump))
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    crate::auth::admin_layer,
                )),
        )
        .route("/login", post(log_in))
        .route("/logout", post(log_out))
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

pub async fn dump(State(state): State<AppState>, _request: Request) -> Response {
    match crate::db::dump(&state.pool).await {
        Ok(v) => Json(v).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn log_in(State(state): State<AppState>, Json(payload): Json<AuthPayload>) -> Response {
    let account = sqlx::query_as::<_, super::db::accounts::Konto>(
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
