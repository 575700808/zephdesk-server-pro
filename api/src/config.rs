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
    /// D批1：CORS 允许的来源（逗号分隔），为空 = 不限制（兼容内网直连）
    pub cors_origins: Vec<String>,
    /// D批1：管理面（/api/admin、/console/admin、/admin）IP 白名单（精确 IP 或 CIDR），为空 = 不限制
    pub admin_ip_whitelist: Vec<String>,
    /// D5：审计保留天数（0 = 永久保留，默认 180）
    pub audit_retention_days: i64,
    /// D7：2FA 强制（REQUIRE_2FA=1 时 console 登录必须已启用 2FA）
    pub require_2fa: bool,
    /// D8：配置下发开关（CONFIG_PUSH_ENABLED，默认关）
    pub config_push_enabled: bool,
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
            cors_origins: std::env::var("CORS_ORIGINS").unwrap_or_default()
                .split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
            admin_ip_whitelist: std::env::var("ADMIN_IP_WHITELIST").unwrap_or_default()
                .split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
            audit_retention_days: std::env::var("AUDIT_RETENTION_DAYS").ok()
                .and_then(|v| v.parse().ok()).unwrap_or(180),
            require_2fa: std::env::var("REQUIRE_2FA").map(|v| v == "1").unwrap_or(false),
            config_push_enabled: std::env::var("CONFIG_PUSH_ENABLED").map(|v| v == "1").unwrap_or(false),
        })
    }
}
