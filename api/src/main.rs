mod bootstrap;
mod config;
mod models;
mod perm;
mod routes;
mod state;
mod token;
mod totp;
mod smtp;
mod oidc;
mod ldap;
mod web;

use anyhow::Result;
use axum::Router;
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
    let app = build_app(state);

    let addr = format!("{}:{}", cfg.listen_host, cfg.listen_port);
    tracing::info!("listening on {addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

fn build_app(state: AppState) -> Router {
    let cfg = state.cfg.clone();
    let mut app = Router::new()
        .nest("/api", routes::api::router())
        .nest("/api/admin", routes::admin::router(state.clone()))
        .nest("/api/user", routes::user::router())
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    // WebClient 静态目录: /web/ （自定义 handler，渲染 index.html 的 custom-config）
    let _ = &cfg.web_dir;
    app = app
        .route("/", axum::routing::get(web::root_redirect))
        // 新路径：/console/web（WebClient）、/console/admin（管理后台）
        .route("/console/web", axum::routing::get(web::web_service))
        .route("/console/web/", axum::routing::get(web::web_service))
        .route("/console/web/{*path}", axum::routing::get(web::web_service))
        .route("/console", axum::routing::get(web::admin_service))
        .route("/console/", axum::routing::get(web::admin_service))
        .route("/console/login", axum::routing::get(web::admin_service))
        .route("/console/admin", axum::routing::get(web::admin_service))
        .route("/console/admin/", axum::routing::get(web::admin_service))
        .route("/console/admin/{*path}", axum::routing::get(web::admin_service))
        // 旧路径兼容
        .route("/web", axum::routing::get(web::web_service))
        .route("/web/", axum::routing::get(web::web_service))
        .route("/web/{*path}", axum::routing::get(web::web_service))
        .route("/admin", axum::routing::get(web::admin_service))
        .route("/admin/", axum::routing::get(web::admin_service))
        .route("/admin/{*path}", axum::routing::get(web::admin_service));

    app.with_state(state)
}
