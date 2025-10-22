use axum::{
    Json,
    extract::State,
};
use uuid::Uuid;

use crate::{
    AppState,
    auth::AuthUser,
    models::{CreateTodoReq, Todo},
};

pub async fn list_todos(
    State(state): State<AppState>,
    axum::Extension(AuthUser(user_id)): axum::Extension<AuthUser>,
) -> Result<Json<Vec<Todo>>, (axum::http::StatusCode, String)> {
    let todos: Vec<Todo> = sqlx::query_as::<_, Todo>("SELECT id, user_id, title, done, created_at, updated_at FROM todos WHERE user_id = $1 ORDER BY created_at DESC")
.bind(user_id)
.fetch_all(&state.db)
.await
.map_err(internal_error)?;
    Ok(Json(todos))
}

pub async fn create_todo(
    State(state): State<AppState>,
    axum::Extension(AuthUser(user_id)): axum::Extension<AuthUser>,
    Json(body): Json<CreateTodoReq>,
) -> Result<Json<Todo>, (axum::http::StatusCode, String)> {
    let id = Uuid::new_v4();

    sqlx::query("INSERT INTO todos (id, user_id, title) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(user_id)
        .bind(&body.title)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;

    let todo: Todo = sqlx::query_as::<_, Todo>(
        "SELECT id, user_id, title, done, created_at, updated_at FROM todos WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;

    Ok(Json(todo))
}

fn internal_error<E: std::fmt::Display>(e: E) -> (axum::http::StatusCode, String) {
    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}
