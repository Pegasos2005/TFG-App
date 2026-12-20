use std::net::SocketAddr;

use anyhow::Context;

/// Settings read from environment variables (and from `.env` in development).
pub struct Config {
    pub bind_addr: SocketAddr,
    pub database_url: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let bind_addr = std::env::var("BIND_ADDR")
            .unwrap_or_else(|_| "127.0.0.1:8080".to_string())
            .parse()
            .context("BIND_ADDR must look like 127.0.0.1:8080")?;

        let database_url =
            std::env::var("DATABASE_URL").context("DATABASE_URL is not set (see .env.example)")?;

        Ok(Self {
            bind_addr,
            database_url,
        })
    }
}
