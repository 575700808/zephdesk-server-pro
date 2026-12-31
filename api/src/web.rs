use axum::{
    extract::{Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::state::AppState;

/// 静态资源缓存策略：
/// - HTML / SPA 入口：no-store（每次都向服务器确认，避免升级后白屏）
/// - 其余静态资源（js/css/png...）：no-cache（用 ETag/Last-Modified 协商，命中 304 更快）
const NO_CACHE: &str = "no-store, max-age=0";
const REVALIDATE: &str = "no-cache, max-age=0";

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
            (
                StatusCode::OK,
                [
                    (axum::http::header::CONTENT_TYPE, ct.to_string()),
                    (axum::http::header::CACHE_CONTROL, REVALIDATE.to_string()),
                ],
                data,
            )
                .into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

/// /console/web2/ 入口：注入 webclient-config 引用（已在 html 内）+ SSO token
pub async fn web2_index(State(st): State<AppState>) -> Response {
    let path = format!("{}/index.html", st.cfg.web2_dir);
    match tokio::fs::read_to_string(&path).await {
        Ok(mut html) => {
            // key 兜底：KEY 环境变量为空时回退 KEY_FILE / /data/id_ed25519.pub（与 index_handler 同源）
            let mut eff_key = st.cfg.key.clone();
            if eff_key.is_empty() {
                for cand in ["/data/id_ed25519.pub", "/app/data/id_ed25519.pub"] {
                    if let Ok(t) = std::fs::read_to_string(cand) {
                        let t = t.trim().to_string();
                        if !t.is_empty() { eff_key = t; break; }
                    }
                }
            }
            let mut cfg = String::new();
            cfg.push_str("app-name=ZephDesk\n");
            let has_any = !st.cfg.id_server.is_empty()
                || !st.cfg.relay_server.is_empty()
                || !st.cfg.api_server.is_empty()
                || !eff_key.is_empty();
            if has_any {
                cfg.push_str("\n[default-settings]\n");
                if !st.cfg.id_server.is_empty() {
                    cfg.push_str(&format!("custom-rendezvous-server={}\n", st.cfg.id_server));
                }
                if !st.cfg.relay_server.is_empty() {
                    cfg.push_str(&format!("relay-server={}\n", st.cfg.relay_server));
                }
                if !st.cfg.api_server.is_empty() {
                    cfg.push_str(&format!("api-server={}\n", st.cfg.api_server));
                }
                if !eff_key.is_empty() {
                    cfg.push_str(&format!("key={}\n", eff_key));
                }
            }
            html = html.replace("{{CUSTOM_CONFIG}}", &cfg);
            // 直接预写 flutter options 存储（连接时读取的 store）：key/服务器地址服务端托管
            let opt_cfg = serde_json::json!({
                "custom-rendezvous-server": st.cfg.id_server,
                "relay-server": st.cfg.relay_server,
                "api-server": st.cfg.api_server,
                "key": eff_key,
            });
            let opt_json = serde_json::to_string(&opt_cfg).unwrap_or_default();
            let prefill = format!(
                "<script>try{{var cfg=JSON.parse('{}');for(var k in cfg){{localStorage.setItem('wc-'+k,cfg[k])}}}}catch(e){{}}\n                try{{var rd=localStorage.getItem('rd-token');var cur=localStorage.getItem('wc-option:local:access_token');\n                if(rd&&rd!==cur){{localStorage.setItem('wc-option:local:access_token',rd);\n                fetch('/api/user/info',{{headers:{{Authorization:'Bearer '+rd}}}}).then(function(r){{return r.json()}}).then(function(d){{if(d&&d.name){{localStorage.setItem('wc-option:local:user_info',JSON.stringify({{name:d.name,status:d.status||1}}))}}}}).catch(function(){{}});\n                }}else if(!rd&&cur){{localStorage.removeItem('wc-option:local:access_token');localStorage.removeItem('wc-option:local:user_info');}}\n                }}catch(e){{}}</script>\n",
                opt_json.replace('\'', "\\'")
            );
            html = html.replace("</head>", &format!("{}\n</head>", prefill));
            // SSO：管理后台 rd-token → WebClient 登录态
            let sso = r#"<script>(function(){try{var t=localStorage.getItem("rd-token");if(t){localStorage.setItem("wc-option:local:access_token",t);var raw=localStorage.getItem("rd-user");var u=raw?JSON.parse(raw):null;if(u){localStorage.setItem("wc-option:local:user_info",JSON.stringify({name:u.username||"",display_name:u.nickname||"",avatar:u.avatar||"",status:u.status||1}));}localStorage.setItem("wc-my-id",u.id||"");}}}catch(e){}})();</script>"#;
            html = html.replace("</head>", &format!("{}\n</head>", sso));
            // ZephDesk 品牌
            html = html.replace("<title>RustDesk</title>", "<title>ZephDesk</title>");
            html = html.replace("ZephDesk (Preview)", "ZephDesk");
            html = html.replace("RustDesk (Preview)", "ZephDesk");
            html = html.replace("content=\"RustDesk\"", "content=\"ZephDesk\"");
            html = html.replace("RustDesk Web Client V2 Preview", "ZephDesk");
            html = html.replace("RustDesk Web Client V2", "ZephDesk");
            (
                StatusCode::OK,
                [
                    (axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8".to_string()),
                    (axum::http::header::CACHE_CONTROL, NO_CACHE.to_string()),
                ],
                html,
            )
                .into_response()
        }
        Err(e) => (StatusCode::NOT_FOUND, format!("webclient2 not found at {path}: {e}")).into_response(),
    }
}

/// 静态文件
pub async fn web2_service(State(st): State<AppState>, req: Request) -> Response {
    let uri_path = req.uri().path().to_string();
    let rel = uri_path
        .strip_prefix("/console/web2")
        .or_else(|| uri_path.strip_prefix("/webclient2"))
        .unwrap_or("")
        .trim_start_matches('/')
        .to_string();
    if rel.is_empty() || rel == "index.html" {
        return web2_index(State(st)).await;
    }
    if rel.contains("..") {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    let file_path = format!("{}/{}", st.cfg.web2_dir, rel);
    match tokio::fs::read(&file_path).await {
        Ok(mut data) => {
            // 品牌替换：main.dart.js 的内置标题、manifest 的应用名
            if rel.ends_with("main.dart.js") || rel.ends_with("lang.js") {
                let t = String::from_utf8_lossy(&data)
                    .replace("RustDesk Web Client V2 (Preview)", "ZephDesk")
                    .replace("RustDesk (Preview)", "ZephDesk")
                    .replace("RustDesk", "ZephDesk")
                    .replace("\" Web Client V2 (Preview)\"", "\"\"")
                    .replace("\" (Preview)\"", "\"\"");
                data = t.into_bytes();
            }
            if rel.ends_with("manifest.json") {
                let t = String::from_utf8_lossy(&data).replace("\"rustdesk\"", "\"zephdesk\"");
                data = t.into_bytes();
            }
            let ct = mime_for(&file_path);
            (
                StatusCode::OK,
                [
                    (axum::http::header::CONTENT_TYPE, ct.to_string()),
                    (axum::http::header::CACHE_CONTROL, REVALIDATE.to_string()),
                ],
                data,
            )
                .into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

/// /webclient-config/index.js：WebClient 服务器配置动态下发
pub async fn web2_config_js(State(st): State<AppState>) -> Response {
    // key 兜底与 index 一致
    let mut eff_key = st.cfg.key.clone();
    if eff_key.is_empty() {
        for cand in ["/data/id_ed25519.pub", "/app/data/id_ed25519.pub"] {
            if let Ok(t) = std::fs::read_to_string(cand) {
                let t = t.trim().to_string();
                if !t.is_empty() { eff_key = t; break; }
            }
        }
    }
    let js = format!(
        "localStorage.setItem('api-server', '{}');\nlocalStorage.setItem('wc-api-server', '{}');\nlocalStorage.setItem('wc-custom-rendezvous-server', '{}');\nlocalStorage.setItem('wc-relay-server', '{}');\nlocalStorage.setItem('wc-key', '{}');\nlocalStorage.setItem('app-name', 'ZephDesk');\nsessionStorage.setItem('wc-custom-app-name', 'ZephDesk');\nsessionStorage.setItem('wc-custom-default:app-name', 'ZephDesk');\n",
        st.cfg.api_server, st.cfg.api_server, st.cfg.id_server, st.cfg.relay_server, eff_key
    );
    (
        StatusCode::OK,
        [
            (axum::http::header::CONTENT_TYPE, "application/javascript; charset=utf-8".to_string()),
            (axum::http::header::CACHE_CONTROL, NO_CACHE.to_string()),
        ],
        js,
    )
        .into_response()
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
            // key 兜底：KEY 环境变量为空时回退 KEY_FILE / /data/id_ed25519.pub（与 admin.rs hbbs_public_key 同源）
            let mut eff_key = st.cfg.key.clone();
            if eff_key.is_empty() {
                for cand in ["/data/id_ed25519.pub", "/app/data/id_ed25519.pub"] {
                    if let Ok(t) = std::fs::read_to_string(cand) {
                        let t = t.trim().to_string();
                        if !t.is_empty() { eff_key = t; break; }
                    }
                }
            }
            let mut cfg = String::new();
            cfg.push_str("app-name=ZephDesk\n");
            let has_any = !st.cfg.id_server.is_empty()
                || !st.cfg.relay_server.is_empty()
                || !st.cfg.api_server.is_empty()
                || !eff_key.is_empty();
            if has_any {
                cfg.push_str("\n[default-settings]\n");
                if !st.cfg.id_server.is_empty() {
                    cfg.push_str(&format!("custom-rendezvous-server={}\n", st.cfg.id_server));
                }
                if !st.cfg.relay_server.is_empty() {
                    cfg.push_str(&format!("relay-server={}\n", st.cfg.relay_server));
                }
                if !st.cfg.api_server.is_empty() {
                    cfg.push_str(&format!("api-server={}\n", st.cfg.api_server));
                }
                if !eff_key.is_empty() {
                    cfg.push_str(&format!("key={}\n", eff_key));
                }
            }
            html = html.replace("{{CUSTOM_CONFIG}}", &cfg);
            // 直接预写 flutter options 存储（连接时读取的 store）：key/服务器地址服务端托管
            let opt_cfg = serde_json::json!({
                "custom-rendezvous-server": st.cfg.id_server,
                "relay-server": st.cfg.relay_server,
                "api-server": st.cfg.api_server,
                "key": eff_key,
            });
            let opt_json = serde_json::to_string(&opt_cfg).unwrap_or_default();
            let prefill = format!(
                "<script>try{{var cfg=JSON.parse('{}');for(var k in cfg){{localStorage.setItem('wc-'+k,cfg[k])}}}}catch(e){{}}\n                try{{var rd=localStorage.getItem('rd-token');var cur=localStorage.getItem('wc-option:local:access_token');\n                if(rd&&rd!==cur){{localStorage.setItem('wc-option:local:access_token',rd);\n                fetch('/api/user/info',{{headers:{{Authorization:'Bearer '+rd}}}}).then(function(r){{return r.json()}}).then(function(d){{if(d&&d.name){{localStorage.setItem('wc-option:local:user_info',JSON.stringify({{name:d.name,status:d.status||1}}))}}}}).catch(function(){{}});\n                }}else if(!rd&&cur){{localStorage.removeItem('wc-option:local:access_token');localStorage.removeItem('wc-option:local:user_info');}}\n                }}catch(e){{}}</script>\n",
                opt_json.replace('\'', "\\'")
            );
            html = html.replace("</head>", &format!("{}\n</head>", prefill));
            (
                StatusCode::OK,
                [
                    (axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8".to_string()),
                    (axum::http::header::CACHE_CONTROL, NO_CACHE.to_string()),
                ],
                html,
            )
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
    // 旧入口 /admin、/admin/* → 302 /console/admin/*（umi 路由只认 /console/ 前缀，/admin 下会白屏）
    if uri_path == "/admin" || uri_path.starts_with("/admin/") {
        let sub = uri_path.strip_prefix("/admin").unwrap_or("");
        let target = if sub.is_empty() { "/console/admin".to_string() } else { format!("/console/admin{}", sub) };
        return (StatusCode::FOUND, [(axum::http::header::LOCATION, target)]).into_response();
    }
    // base 已改为 /console/：静态资源在 /console/<file>，路由在 /console/(login|admin/*|user/*)
    // 兼容旧的 /console/admin/* 与 /admin/*
    let rel = uri_path
        .strip_prefix("/console/admin")
        .or_else(|| uri_path.strip_prefix("/console/web"))
        .or_else(|| uri_path.strip_prefix("/console"))
        .or_else(|| uri_path.strip_prefix("/admin"))
        .unwrap_or("")
        .trim_start_matches('/')
        .to_string();
    // 静态资源判定：带扩展名的才算文件，其余走 SPA fallback
    let looks_like_file = rel.contains('.') && !rel.ends_with('/');

    if looks_like_file && !rel.contains("..") {
        let file_path = format!("{}/{}", st.cfg.admin_dir, rel);
        if let Ok(data) = tokio::fs::read(&file_path).await {
            let ct = mime_for(&file_path);
            return (
                StatusCode::OK,
                [
                    (axum::http::header::CONTENT_TYPE, ct.to_string()),
                    (axum::http::header::CACHE_CONTROL, REVALIDATE.to_string()),
                ],
                data,
            )
                .into_response();
        }
    }

    // SPA fallback
    let index_path = format!("{}/index.html", st.cfg.admin_dir);
    match tokio::fs::read_to_string(&index_path).await {
        Ok(html) => {
            // favicon：umi 对 favicons/links 配置行为不稳，服务端直接注入 link
            let html = if !html.contains("shortcut icon") {
                html.replace(
                    "</head>",
                    "<link rel=\"shortcut icon\" href=\"/console/favicon.ico\" type=\"image/x-icon\"/>\n</head>",
                )
            } else {
                html
            };
            (
                StatusCode::OK,
                [
                    (axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8".to_string()),
                    (axum::http::header::CACHE_CONTROL, NO_CACHE.to_string()),
                ],
                html,
            )
                .into_response()
        }
        Err(e) => (StatusCode::NOT_FOUND, format!("admin ui not found at {index_path}: {e}")).into_response(),
    }
}

/// 根路径 / → 302 跳转到 /console/login
pub async fn root_redirect() -> Response {
    (StatusCode::FOUND, [(axum::http::header::LOCATION, "/console/login")]).into_response()
}
