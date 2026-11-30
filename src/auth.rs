use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
use tokio::sync::RwLock;

use crate::AppState;
use crate::api::db::permissions::CreatePermisje;

pub struct Auth {
    tokens: RwLock<HashMap<Token, (AccountId, Instant)>>,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct Token(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AccountId(pub i32);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Permissions {
    pub client: i32,
    pub employee: i32,
    pub tech_support: i32,
    pub admin: i32,
}

impl Permissions {
    pub const ADMIN: Permissions = Permissions {
        client: 0,
        employee: 1,
        tech_support: 0,
        admin: 1,
    };

    pub const CLIENT: Permissions = Permissions {
        client: 1,
        employee: 0,
        tech_support: 0,
        admin: 0,
    };

    pub const EMPLOYEE: Permissions = Permissions {
        client: 0,
        employee: 1,
        tech_support: 0,
        admin: 0,
    };

    pub fn into_db_permission(self) -> CreatePermisje {
        CreatePermisje {
            Klient: self.client,
            Pracownik: self.employee,
            ObslugaTechniczna: self.tech_support,
            Administacja: self.admin,
        }
    }
}

impl Auth {
    const EXPIRE_TIME: Duration = Duration::from_hours(5);

    pub fn new() -> Self {
        Self {
            tokens: RwLock::new(HashMap::new()),
        }
    }

    pub async fn drop_expired(&self) {
        self.tokens
            .write()
            .await
            .retain(|_, (_, t)| *t >= Instant::now());
    }

    pub async fn drop_token(&self, token: Token) {
        log::debug!(
            "drop token: {}, total: {}",
            token.0,
            self.tokens.read().await.len()
        );

        let _ = self.tokens.write().await.remove(&token);
    }

    pub async fn add_user(&self, id: AccountId) -> Token {
        let mut token;
        loop {
            let bytes: [u8; 32] = rand::random();
            token = Token(hex::encode(bytes));

            if !self.has_token(&token).await {
                break;
            }
        }

        log::debug!(
            "added token: {} {}, total: {}",
            token.0,
            id.0,
            self.tokens.read().await.len()
        );

        let _ = self
            .tokens
            .write()
            .await
            .insert(token.clone(), (id, Instant::now() + Self::EXPIRE_TIME));

        token
    }

    pub async fn has_token(&self, token: &Token) -> bool {
        self.tokens.read().await.contains_key(token)
    }

    pub async fn get_account(&self, token: Token) -> Option<AccountId> {
        let (id, expire_time) = self.tokens.read().await.get(&token).cloned()?;

        if expire_time < Instant::now() {
            let _ = self.tokens.write().await.remove(&token);
            return None;
        }

        Some(id)
    }
}

pub async fn check_permissions(
    state: &super::AppState,
    token: Token,
    required: Permissions,
) -> bool {
    let Some(account_id) = state.auth.get_account(token).await else {
        return false;
    };

    let Ok(account) = super::api::db::accounts::load_one(&state.pool, account_id.0).await else {
        return false;
    };

    let Ok(permissions) =
        super::api::db::permissions::load_one(&state.pool, account.Permisje).await
    else {
        return false;
    };

    permissions.Klient >= required.client
        && permissions.Pracownik >= required.employee
        && permissions.ObslugaTechniczna >= required.tech_support
        && permissions.Administacja >= required.admin
}

pub async fn permission_layer_wrapper(
    state: AppState,
    request: Request,
    next: Next,
    required: Permissions,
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

    let token = Token(value.to_string());

    if !check_permissions(&state, token, required).await {
        return StatusCode::FORBIDDEN.into_response();
    }

    next.run(request).await
}

pub async fn admin_layer(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let required = Permissions {
        client: 0,
        employee: 1,
        tech_support: 0,
        admin: 1,
    };

    permission_layer_wrapper(state, request, next, required).await
}

pub async fn client_layer(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let required = Permissions {
        client: 1,
        employee: 0,
        tech_support: 0,
        admin: 0,
    };

    permission_layer_wrapper(state, request, next, required).await
}

pub fn auth_layer_builder(
    required: Permissions,
) -> impl AsyncFn(State<AppState>, Request, Next) -> Response {
    async move |state: State<AppState>, request: Request, next: Next| -> Response {
        permission_layer_wrapper(state.0, request, next, required).await
    }
}
