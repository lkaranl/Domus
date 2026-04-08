use dotenvy::dotenv;
use std::env;

pub struct Config {
    pub database_url: String,
    pub server_port: String,
}

impl Config {
    pub fn from_env() -> Self {
        dotenv().ok();

        Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL deve estar configurado"),
            server_port: env::var("PORT").unwrap_or_else(|_| "3000".to_string()),
        }
    }
}
