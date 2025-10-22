use dotenvy::dotenv;
use std::env;

#[derive(Clone)]
pub struct Config{
    pub database_url: String,
    pub jwt_secret: String,
    pub port: u16,
}


impl Config{
    pub fn from_env() ->Self{
        dotenv().ok();
        Self{
            database_url: env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://app/db".to_string()),
            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            port: env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080),
        }
    }
}