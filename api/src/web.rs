use axum::{
    extract::{Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::state::AppState;

/// /web 路径的服务 handler：空路径(/web, /web/)渲染 index.html 并注入 custom-config，
/// 其余路径按静态文件从 web_dir 读取。
pub async fn web_service(State(st): State<AppState>, req: Request) -> Response {
    let uri_path = req.uri().path().to_string();
    // 去掉 /web 前缀，得到相对路径
    let rel = uri_path
        .strip_prefix("/console/web")
        .or_else(|| uri_path.strip_prefix("/web"))
        .unwrap_or("")
        .trim_start_matches('/')
        .to_string();

    if rel.is_empty() || rel == "index.html" {
        return index_handler(State(st)).await;
    }

    let file_path = format!("{}/{}", st.cfg.web_dir, rel);
    match tokio::fs::read(&file_path).await {
        Ok(data) => {
            let ct = mime_for(&file_path);
            (StatusCode::OK, [(axum::http::header::CONTENT_TYPE, ct)], data).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

fn mime_for(p: &str) -> &'static str {
    let lower = p.to_lowercase();
    if lower.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if lower.ends_with(".js") {
        "application/javascript; charset=utf-8"
    } else if lower.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if lower.ends_with(".json") {
        "application/json"
    } else if lower.ends_with(".wasm") {
        "application/wasm"
    } else if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".svg") {
        "image/svg+xml"
    } else if lower.ends_with(".woff2") {
        "font/woff2"
    } else if lower.ends_with(".ttf") {
        "font/ttf"
    } else if lower.ends_with(".ico") {
        "image/x-icon"
    } else {
        "application/octet-stream"
    }
}

/// 渲染 /web/ 的 index.html，替换 {{CUSTOM_CONFIG}}
pub async fn index_handler(State(st): State<AppState>) -> Response {
    let path = format!("{}/index.html", st.cfg.web_dir);
    match tokio::fs::read_to_string(&path).await {
        Ok(mut html) => {
            let mut cfg = String::new();
            if !st.cfg.id_server.is_empty() {
                cfg.push_str(&format!("custom-rendezvous-server={}\n", st.cfg.id_server));
            }
            if !st.cfg.relay_server.is_empty() {
                cfg.push_str(&format!("relay-server={}\n", st.cfg.relay_server));
            }
            if !st.cfg.api_server.is_empty() {
                cfg.push_str(&format!("api-server={}\n", st.cfg.api_server));
            }
            if !st.cfg.key.is_empty() {
                cfg.push_str(&format!("key={}\n", st.cfg.key));
            }
            cfg.push_str("local-assets=Y\n");
            html = html.replace("{{CUSTOM_CONFIG}}", &cfg);
            (StatusCode::OK, [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")], html)
                .into_response()
        }
        Err(e) => {
            (StatusCode::NOT_FOUND, format!("web client not found at {path}: {e}")).into_response()
        }
    }
}


/// 管理前端（React/Umi SPA）静态服务：/admin/*
/// 静态文件存在则返回；否则回落到 index.html（前端路由由 SPA 处理）
pub async fn admin_service(State(st): State<AppState>, req: Request) -> Response {
    let uri_path = req.uri().path().to_string();
    let rel = uri_path
        .strip_prefix("/console/admin")
        .or_else(|| uri_path.strip_prefix("/admin"))
        .unwrap_or("")
        .trim_start_matches('/')
        .to_string();

    if !rel.is_empty() && !rel.contains("..") {
        let file_path = format!("{}/{}", st.cfg.admin_dir, rel);
        if let Ok(data) = tokio::fs::read(&file_path).await {
            let ct = mime_for(&file_path);
            return (StatusCode::OK, [(axum::http::header::CONTENT_TYPE, ct)], data).into_response();
        }
    }

    // SPA fallback
    let index_path = format!("{}/index.html", st.cfg.admin_dir);
    match tokio::fs::read_to_string(&index_path).await {
        Ok(html) => (StatusCode::OK, [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")], html).into_response(),
        Err(e) => (StatusCode::NOT_FOUND, format!("admin ui not found at {index_path}: {e}")).into_response(),
    }
}

/// 根路径 / → 302 跳转到 /console/login
pub async fn root_redirect() -> Response {
    (StatusCode::FOUND, [(axum::http::header::LOCATION, "/console/login")]).into_response()
}
