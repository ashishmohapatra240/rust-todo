use crate::AppState;
use crate::routes::auth::*;
use axum::{
    Router,
    routing::post,
};

pub mod auth;
pub mod todos;

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/auth/signup", post(signup))
        .route("/auth/login", post(login))
}
