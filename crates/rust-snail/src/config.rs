use anyhow::{Context, Result};
use std::env;

#[derive(Debug, Clone)]
pub struct SnailConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub environment: String,
    pub log_level: String,
}

impl SnailConfig {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();
        Ok(Self {
            host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8080),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite:rust_snail.db".to_string()),
            environment: env::var("RUST_SNAIL_ENV").unwrap_or_else(|_| "development".to_string()),
            log_level: env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
        })
    }

    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub fn validate(&self) -> Result<()> {
        if self.port == 0 {
            anyhow::bail!("PORT must be between 1 and 65535");
        }
        if self.database_url.is_empty() {
            anyhow::bail!("DATABASE_URL cannot be empty");
        }
        if !["development", "test", "production"].contains(&self.environment.as_str()) {
            anyhow::bail!("RUST_SNAIL_ENV must be development, test, or production");
        }
        Ok(())
    }

    pub fn require_secret(name: &str) -> Result<String> {
        env::var(name).with_context(|| format!("{name} must be set"))
    }
}
