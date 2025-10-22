mod auth;
mod config;
mod models;
mod db;
mod routes;

use axum::{http::StatusCode, middleware, routing::get, Router};
use auth::{require_auth, JwtKeys};
use config::Config;
use db::{connect_db, run_migrations, Db};
use routes::api_router;
use tracing::{info, Level};

#[derive(Clone)]
pub struct AppState {
pub db: Db,
pub keys: JwtKeys,
}


#[tokio::main]
async fn main() -> anyhow::Result<()> {
tracing_subscriber::fmt()
.with_max_level(Level::INFO)
.with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
.init();


let cfg = Config::from_env();
info!("Starting server on port {}", cfg.port);


let db = connect_db(&cfg.database_url).await?;
run_migrations(&db).await.expect("migrations");


let keys = JwtKeys::new(&cfg.jwt_secret);


let state = AppState { db, keys: keys.clone() };


// Public API
let public_api = api_router();

let protected = Router::new()
.route("/todos", get(routes::todos::list_todos).post(routes::todos::create_todo))
.layer(middleware::from_fn(require_auth));


async fn inject_keys(
    axum::extract::State(keys): axum::extract::State<JwtKeys>,
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Result<axum::response::Response, StatusCode> {
    req.extensions_mut().insert(keys);
    Ok(next.run(req).await)
}

let app = Router::new()
.nest("/api", public_api)
.nest("/api", protected)
.route("/healthz", get(|| async { "ok" }))
.layer(axum::middleware::from_fn_with_state(state.keys.clone(), inject_keys))
.with_state(state);


let listener = tokio::net::TcpListener::bind(std::net::SocketAddr::from(([0, 0, 0, 0], cfg.port))).await?;
axum::serve(listener, app).await?;


Ok(())
}