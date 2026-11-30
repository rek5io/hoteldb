pub mod db;

use crate::AppState;
use axum::Router;

pub fn router(state: AppState) -> Router<AppState> {
    Router::new().merge(db::router(state.clone()))
}
