mod bootstrap;
mod config;
mod models;
mod perm;
mod pwd;
mod routes;
mod crypto;
mod build_worker;
mod gh_exec;
mod state;
mod token;
mod totp;
mod smtp;
mod oidc;
mod ldap;
mod web;

use anyhow::Result;
use axum::Router;
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{DefaultPredicate, NotForContentType, Predicate};
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};
use axum::extract::ConnectInfo;
use axum::response::IntoResponse;

use crate::state::AppState;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cfg = config::Config::from_env()?;
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(10)
        .connect(&cfg.database_url)
        .await?;

    state::run_migrations(&pool).await?;

    // 空库首启：自动建 admin（密码打到日志 + 强制改密）
    if let Err(e) = bootstrap::ensure_admin(&pool).await {
        tracing::warn!("ensure_admin failed: {e}");
    }

    let state = AppState {
        pool,
        cfg: cfg.clone(),
        login_limits: std::sync::Arc::new(tokio::sync::Mutex::new(std::collections::HashMap::new())),
    };
    build_worker::spawn_worker(state.clone());
    // D5：审计保留定时清理（每 6h 一次，AUDIT_RETENTION_DAYS=0 永久保留）
    {
        let st = state.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(std::time::Duration::from_secs(6 * 3600));
            loop {
                tick.tick().await;
                let days = st.cfg.audit_retention_days;
                if days <= 0 { continue; }
                let cutoff = chrono::Utc::now() - chrono::Duration::days(days);
                let mut conn = match st.pool.acquire().await {
                    Ok(c) => c,
                    Err(e) => { tracing::warn!("[audit_retention] acquire failed: {}", e); continue; }
                };
                // 触发器拦截普通 DELETE；replica 模式是 superuser 特权，保留策略是唯一合法删除路径
                if let Err(e) = sqlx::query("SET session_replication_role = replica").execute(&mut *conn).await {
                    tracing::warn!("[audit_retention] set replica failed: {}", e);
                    continue;
                }
                for (tbl, sql) in [
                    ("audit_conns", "DELETE FROM audit_conns WHERE created_at < $1"),
                    ("audit_files", "DELETE FROM audit_files WHERE created_at < $1"),
                    ("audit_consoles", "DELETE FROM audit_consoles WHERE created_at < $1"),
                ] {
                    match sqlx::query(sql).bind(cutoff).execute(&mut *conn).await {
                        Ok(r) if r.rows_affected() > 0 => tracing::info!("[audit_retention] {} purged {} rows", tbl, r.rows_affected()),
                        Ok(_) => {}
                        Err(e) => tracing::warn!("[audit_retention] {} failed: {}", tbl, e),
                    }
                }
                let _ = sqlx::query("SET session_replication_role = DEFAULT").execute(&mut *conn).await;
            }
        });
    }
    let app = build_app(state);

    let addr = format!("{}:{}", cfg.listen_host, cfg.listen_port);
    tracing::info!("listening on {addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    ).await?;
    Ok(())
}

/// D批1：IP 是否命中白名单（精确 IP 或 CIDR）
fn ip_in_whitelist(ip: &std::net::IpAddr, rules: &[String]) -> bool {
    use std::net::IpAddr;
    for r in rules {
        let r = r.trim();
        if r.is_empty() { continue; }
        if let Ok(rid) = r.parse::<IpAddr>() {
            if &rid == ip { return true; }
        } else if let Some((net, bits)) = r.rsplit_once('/') {
            if let (Ok(nid), Ok(b)) = (net.parse::<IpAddr>(), bits.parse::<u32>()) {
                let hit = match (nid, ip) {
                    (IpAddr::V4(n), IpAddr::V4(i)) => {
                        let m = if b == 0 { 0u32 } else if b >= 32 { !0u32 } else { !0u32 << (32 - b) };
                        (u32::from(n) & m) == (u32::from(*i) & m)
                    }
                    (IpAddr::V6(n), IpAddr::V6(i)) => {
                        let m = if b == 0 { 0u128 } else if b >= 128 { !0u128 } else { !0u128 << (128 - b) };
                        (u128::from(n) & m) == (u128::from(*i) & m)
                    }
                    _ => false,
                };
                if hit { return true; }
            }
        }
    }
    false
}

/// D批1：管理面 IP 白名单守卫（ADMIN_IP_WHITELIST 未配置 = 不限制）
async fn admin_guard_middleware(
    axum::extract::State(st): axum::extract::State<AppState>,
    ConnectInfo(peer): ConnectInfo<std::net::SocketAddr>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let wl = &st.cfg.admin_ip_whitelist;
    if !wl.is_empty() {
        let path = req.uri().path();
        // 仅拦截管理面（/api/admin、/console/admin、旧 /admin）
        let is_admin = path.starts_with("/api/admin")
            || path.starts_with("/console/admin")
            || path.starts_with("/admin");
        if is_admin {
            let hdrs = req.headers();
            // 防伪造：仅当 peer 是本机/内网/链路本地（含反代）时才信任 XFF 取真实来源；
            // 公网直连时只认 peer IP，攻击者伪造 XFF 无法绕过白名单
            fn is_trusted_peer(ip: std::net::IpAddr) -> bool {
                match ip {
                    std::net::IpAddr::V4(v4) => {
                        v4.is_loopback() || v4.is_private() || v4.is_link_local()
                    }
                    std::net::IpAddr::V6(v6) => {
                        v6.is_loopback() || v6.is_unique_local() || (v6.segments()[0] & 0xffc0) == 0xfe80
                    }
                }
            }
            let ip: std::net::IpAddr = if is_trusted_peer(peer.ip()) {
                let xff = hdrs.get("x-forwarded-for")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.split(',').next())
                    .map(|v| v.trim().to_string())
                    .filter(|v| !v.is_empty())
                    .or_else(|| hdrs.get("x-real-ip").and_then(|v| v.to_str().ok()).map(|v| v.trim().to_string()))
                    .unwrap_or_default();
                xff.parse().unwrap_or(peer.ip())
            } else {
                peer.ip()
            };
            if !ip_in_whitelist(&ip, wl) {
                tracing::warn!("[admin_guard] denied {} -> {}", ip, path);
                return axum::response::IntoResponse::into_response(crate::routes::AppError::forbidden("AdminIPDenied"));
            }
        }
    }
    next.run(req).await
}

fn build_app(state: AppState) -> Router {
    let cfg = state.cfg.clone();
    let mut app = Router::new()
        .nest("/api", routes::api::router())
        .nest("/api/admin", routes::admin::router(state.clone()))
        .nest("/api/user", routes::user::router());

    // WebClient 静态目录: /web/ （自定义 handler，渲染 index.html 的 custom-config）
    let _ = &cfg.web_dir;
    app = app
        .route("/", axum::routing::get(web::root_redirect))
        // 新路径：/console/web（WebClient）、/console/admin（管理后台）
        .route("/console/web2", axum::routing::get(web::web2_index))
        .route("/webclient-config/index.js", axum::routing::get(web::web2_config_js))
        .route("/console/web2/", axum::routing::get(web::web2_service))
        .route("/console/web2/{*path}", axum::routing::get(web::web2_service))
        .route("/webclient2", axum::routing::get(web::web2_index))
        .route("/webclient2/", axum::routing::get(web::web2_service))
        .route("/webclient2/{*path}", axum::routing::get(web::web2_service))
        .route("/console/web", axum::routing::get(web::web2_index))
        .route("/console/web/", axum::routing::get(web::web2_index))
        .route("/console/web/{*path}", axum::routing::get(web::web2_service))
        .route("/console", axum::routing::get(web::admin_service))
        .route("/console/", axum::routing::get(web::admin_service))
        .route("/console/login", axum::routing::get(web::admin_service))
        .route("/console/admin", axum::routing::get(web::admin_service))
        .route("/console/admin/", axum::routing::get(web::admin_service))
        .route("/console/admin/{*path}", axum::routing::get(web::admin_service))
        // base=/console/ 后的静态资源与 SPA 路由（login / admin/* / user/*）
        .route("/console/{*path}", axum::routing::get(web::admin_service))
        // 旧路径兼容
        .route("/web", axum::routing::get(web::web_service))
        .route("/web/", axum::routing::get(web::web_service))
        .route("/web/{*path}", axum::routing::get(web::web_service))
        .route("/admin", axum::routing::get(web::admin_service))
        .route("/admin/", axum::routing::get(web::admin_service))
        .route("/admin/{*path}", axum::routing::get(web::admin_service))
        // 放在所有 route 之后：axum 的 layer 只对已添加的路由生效
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            admin_guard_middleware,
        ))
        .layer(
            // 只压静态资源（js/wasm/png/svg…）：WebClient 的 Dart HTTP 客户端对 JSON 响应
            // 不会自动解 gzip，压缩 /api/* 的 JSON 会导致 "FormatException: SyntaxError"。
            // 所以排除 application/json（以及默认排除项）。
            CompressionLayer::new().compress_when(
                DefaultPredicate::new().and(NotForContentType::new("application/json")),
            ),
        )
        .layer({
            // D批1：CORS 白名单（CORS_ORIGINS 未配置时保持宽松，兼容内网直连部署）
            if cfg.cors_origins.is_empty() {
                CorsLayer::permissive()
            } else {
                use axum::http::{header, HeaderValue, Method};
                let origins: Vec<HeaderValue> = cfg.cors_origins.iter()
                    .filter_map(|o| o.trim().parse::<HeaderValue>().ok())
                    .collect();
                CorsLayer::new()
                    .allow_origin(origins)
                    .allow_methods([
                        Method::GET, Method::POST, Method::PUT,
                        Method::DELETE, Method::PATCH, Method::OPTIONS,
                    ])
                    .allow_headers([
                        header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT,
                        header::ORIGIN,
                        header::ACCESS_CONTROL_REQUEST_HEADERS,
                        header::ACCESS_CONTROL_REQUEST_METHOD,
                    ])
                    .allow_credentials(true)
            }
        })
        .layer(TraceLayer::new_for_http());

    app.with_state(state)
}
