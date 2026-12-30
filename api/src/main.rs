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
        .route("/console/web", axum::routing::get(web::web_service))
        .route("/console/web/", axum::routing::get(web::web_service))
        .route("/console/web/{*path}", axum::routing::get(web::web_service))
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
        .layer(
            // 只压静态资源（js/wasm/png/svg…）：WebClient 的 Dart HTTP 客户端对 JSON 响应
            // 不会自动解 gzip，压缩 /api/* 的 JSON 会导致 "FormatException: SyntaxError"。
            // 所以排除 application/json（以及默认排除项）。
            CompressionLayer::new().compress_when(
                DefaultPredicate::new().and(NotForContentType::new("application/json")),
            ),
        )
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    app.with_state(state)
}
