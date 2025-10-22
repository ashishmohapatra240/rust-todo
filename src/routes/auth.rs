use axum::{Json, extract::State};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    AppState,
    auth::{generate_token, hash_password, verify_password},
    models::{AuthRes, SignInReq, SignUpReq},
};

pub async fn signup(
    State(state): State<AppState>,
    Json(payload): Json<SignUpReq>,
) -> Result<Json<AuthRes>, (axum::http::StatusCode, String)> {
    let exists: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE email = $1")
        .bind(&payload.email)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;

    if exists.is_some() {
        return Err((
            axum::http::StatusCode::BAD_REQUEST,
            "User already exists".into(),
        ));
    }

    let password_hash = hash_password(&payload.password).map_err(internal_error)?;
    let user_id = Uuid::new_v4();

    sqlx::query("INSERT INTO users (id, name, email, password_hash) VALUES ($1, $2, $3, $4)")
        .bind(user_id)
        .bind(&payload.name)
        .bind(&payload.email)
        .bind(&password_hash)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;

    let token = generate_token(user_id, &state.keys);
    Ok(Json(AuthRes { token }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<SignInReq>,
) -> Result<Json<AuthRes>, (axum::http::StatusCode, String)> {
    let row = sqlx::query("SELECT id, password_hash FROM users WHERE email = $1")
        .bind(&payload.email)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;

    let Some(row) = row else {
        return Err((
            axum::http::StatusCode::UNAUTHORIZED,
            "Invalid credentials".into(),
        ));
    };

    let user_id: Uuid = row.get("id");
    let password_hash: String = row.get("password_hash");

    if !verify_password(&payload.password, &password_hash).map_err(internal_error)? {
        return Err((
            axum::http::StatusCode::UNAUTHORIZED,
            "Invalid credentials".into(),
        ));
    }

    let token = generate_token(user_id, &state.keys);
    Ok(Json(AuthRes { token }))
}

fn internal_error<E: std::fmt::Display>(e: E) -> (axum::http::StatusCode, String) {
    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}
