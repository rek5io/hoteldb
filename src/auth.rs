use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
use tokio::sync::RwLock;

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
        let _ = self.tokens.write().await.remove(&token);
    }

    pub async fn add_user(&self, token: Token, id: AccountId) {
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
            .insert(token, (id, Instant::now() + Self::EXPIRE_TIME));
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
