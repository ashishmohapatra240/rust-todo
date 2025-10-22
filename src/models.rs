use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[allow(dead_code)]
#[derive(Serialize, sqlx::FromRow, Debug, Clone)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, sqlx::FromRow, Debug, Clone)]
pub struct Todo {
    pub id: Uuid,
    pub user_id: Uuid,
    pub title: String,
    pub done: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

//DTOs
#[derive(Deserialize)]
pub struct SignUpReq {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct SignInReq {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthRes {
    pub token: String,
}

#[derive(Deserialize)]
pub struct CreateTodoReq {
    pub title: String,
}

#[allow(dead_code)]
#[derive(Deserialize)]
pub struct UpdateTodoReq {
    pub title: Option<String>,
    pub done: Option<bool>,
}

impl Todo {
    pub fn new(user_id: Uuid, title: &str) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            title: title.to_string(),
            done: false,
            created_at: Utc::now(),
            updated_at: None,
        }
    }
}
