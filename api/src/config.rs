use anyhow::{anyhow, Result};

#[derive(Clone, Debug)]
pub struct Config {
    pub listen_host: String,
    pub listen_port: u16,
    pub database_url: String,
    pub jwt_key: String,
    pub web_dir: String,
    pub web2_dir: String,
    pub admin_dir: String,
    pub id_server: String,
    pub relay_server: String,
    pub api_server: String,
    pub key: String,
    pub web_client: bool,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let database_url = std::env::var("DATABASE_URL")
            .map_err(|_| anyhow!("DATABASE_URL is required (postgres://...)"))?;
        let jwt_key = std::env::var("JWT_KEY")
            .or_else(|_| std::env::var("RUSTDESK_API_JWT_KEY"))
            .unwrap_or_else(|_| "".to_string());
        Ok(Self {
            listen_host: std::env::var("LISTEN_HOST").unwrap_or_else(|_| "0.0.0.0".into()),
            listen_port: std::env::var("LISTEN_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(21114),
            database_url,
            jwt_key,
            web_dir: std::env::var("WEB_DIR").unwrap_or_else(|_| "/app/web".into()),
            web2_dir: std::env::var("WEB2_DIR").unwrap_or_else(|_| "/app/web2".into()),
            admin_dir: std::env::var("ADMIN_DIR").unwrap_or_else(|_| "/app/admin".into()),
            id_server: std::env::var("ID_SERVER").unwrap_or_default(),
            relay_server: std::env::var("RELAY_SERVER").unwrap_or_default(),
            api_server: std::env::var("API_SERVER").unwrap_or_default(),
            key: std::env::var("KEY").unwrap_or_default(),
            web_client: std::env::var("WEB_CLIENT").map(|v| v != "0").unwrap_or(true),
        })
    }
}
