pub mod db;
pub mod front;

use crate::AppState;
use axum::Router;

pub fn router(state: AppState) -> Router<AppState> {
    Router::new()
        .nest("/db", db::router(state.clone()))
        .nest("/front", front::router(state.clone()))
}
