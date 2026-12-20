use std::net::SocketAddr;

use anyhow::Context;

/// Settings read from environment variables (and from `.env` in development).
#[derive(Debug)]
pub struct Config {
    pub bind_addr: SocketAddr,
    pub database_url: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// Builds the config from any source of variables. Tests pass a closure
    /// instead of touching the real environment: in Rust 2024 `set_var` is
    /// `unsafe` (not thread-safe), and this workspace forbids `unsafe`.
    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> anyhow::Result<Self> {
        let bind_addr = lookup("BIND_ADDR")
            .unwrap_or_else(|| "127.0.0.1:8080".to_string())
            .parse()
            .context("BIND_ADDR must look like 127.0.0.1:8080")?;

        let database_url =
            lookup("DATABASE_URL").context("DATABASE_URL is not set (see .env.example)")?;

        Ok(Self {
            bind_addr,
            database_url,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fake environment built from `(name, value)` pairs.
    fn vars(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        }
    }

    #[test]
    fn uses_default_bind_addr() {
        let config = Config::from_lookup(vars(&[("DATABASE_URL", "postgres://db")])).unwrap();

        assert_eq!(config.bind_addr.to_string(), "127.0.0.1:8080");
        assert_eq!(config.database_url, "postgres://db");
    }

    #[test]
    fn reads_bind_addr() {
        let config = Config::from_lookup(vars(&[
            ("BIND_ADDR", "0.0.0.0:9000"),
            ("DATABASE_URL", "postgres://db"),
        ]))
        .unwrap();

        assert_eq!(config.bind_addr.to_string(), "0.0.0.0:9000");
    }

    #[test]
    fn rejects_invalid_bind_addr() {
        let error = Config::from_lookup(vars(&[
            ("BIND_ADDR", "not-an-address"),
            ("DATABASE_URL", "postgres://db"),
        ]))
        .unwrap_err();

        assert!(error.to_string().contains("BIND_ADDR"));
    }

    #[test]
    fn requires_database_url() {
        let error = Config::from_lookup(vars(&[])).unwrap_err();

        assert!(error.to_string().contains("DATABASE_URL"));
    }
}
