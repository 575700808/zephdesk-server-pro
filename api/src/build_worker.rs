use std::time::Duration;
use tracing::{info, warn};

/// 后台 worker：轮询 queued 状态的构建任务，统一走 GitHub Actions。
/// 流程：workflow_dispatch → 轮询 run → 下载 artifact → /app/data/artifacts/<job_id>/
pub fn spawn_worker(st: crate::state::AppState) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(15)).await;
            if let Err(e) = tick(&st).await {
                warn!("build worker tick error: {e}");
            }
        }
    });
}

fn workflow_for(platform: &str) -> &'static str {
    match platform {
        "windows" => "zephdesk-windows.yml",
        "linux" => "zephdesk-linux.yml",
        "macos" | "mac" => "zephdesk-macos.yml",
        "android" => "zephdesk-android.yml",
        _ => "zephdesk-linux.yml",
    }
}

async fn tick(st: &crate::state::AppState) -> Result<(), String> {
    use sqlx::Row;

    // 1) 有正在跑（run_id 已记录）的 github 任务 → 先推进它
    let running = sqlx::query(
        "SELECT id, message FROM build_jobs WHERE status='running' AND builder='github' ORDER BY id ASC LIMIT 1",
    ).fetch_optional(&st.pool).await.map_err(|e| e.to_string())?;
    if let Some(r) = running {
        let id: i64 = r.get("id");
        let msg: String = r.try_get("message").unwrap_or_default();
        // message 里放 "gh:run=<id>" 记录 run_id
        if let Some(run_id) = parse_run_id(&msg) {
            match poll_run(st, id, run_id).await {
                Ok(()) => {}
                Err(e) => { warn!("build job {id} poll error: {e}"); }
            }
            return Ok(());
        }
    }

    // 2) 取一个新 queued 任务
    let row = sqlx::query(
        "SELECT id, brand_name, platform, builder, source_pkg_id FROM build_jobs WHERE status='queued' ORDER BY id ASC LIMIT 1",
    ).fetch_optional(&st.pool).await.map_err(|e| e.to_string())?;
    let Some(row) = row else { return Ok(()) };
    let id: i64 = row.get("id");
    let platform: String = row.get("platform");
    let brand_name: String = row.try_get("brand_name").unwrap_or_else(|_| "ZephDesk".to_string());

    // 置 running
    let _ = sqlx::query("UPDATE build_jobs SET status='running', progress=5, message='任务已开始', updated_at=now() WHERE id=$1")
        .bind(id).execute(&st.pool).await;

    // 读配置
    let cfg = match crate::gh_exec::load_cfg(&st.pool).await {
        Ok(c) => c,
        Err(e) => {
            let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
                .bind(format!("GitHub 未配置: {e}")).bind(id).execute(&st.pool).await;
            return Ok(());
        }
    };
    let proxy = build_proxy_url(&st.pool).await;
    let gh = match crate::gh_exec::GhClient::new(crate::gh_exec::GhCfg {
        repo: cfg.repo.clone(), token: cfg.token.clone(), workflow: cfg.workflow.clone(),
    }, proxy.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
                .bind(format!("GitHub 客户端初始化失败: {e}")).bind(id).execute(&st.pool).await;
            return Ok(());
        }
    };

    let wf = if !cfg.workflow.is_empty() { cfg.workflow.clone() } else { workflow_for(&platform).to_string() };

    // dispatch
    let inputs = serde_json::json!({ "brand_name": brand_name });
    if let Err(e) = gh.dispatch(&wf, &inputs).await {
        let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
            .bind(format!("触发 workflow 失败: {e}")).bind(id).execute(&st.pool).await;
        return Ok(());
    }
    let _ = sqlx::query("UPDATE build_jobs SET progress=15, message=$1, updated_at=now() WHERE id=$2")
        .bind(format!("已触发 {wf}，等待 GitHub 分配 run")).bind(id).execute(&st.pool).await;
    info!("build job {id}: dispatched {wf}");

    // 找 run_id（dispatch 后不一定立刻出现，等几轮）
    let mut run_id = 0i64;
    for _ in 0..6 {
        tokio::time::sleep(Duration::from_secs(5)).await;
        if let Ok(Some((rid, _stt))) = gh.latest_run(&wf).await {
            if rid > 0 { run_id = rid; break; }
        }
    }
    if run_id == 0 {
        let _ = sqlx::query("UPDATE build_jobs SET message='已触发但未拿到 run_id（请查仓库 Actions 页面）', updated_at=now() WHERE id=$1")
            .bind(id).execute(&st.pool).await;
        return Ok(());
    }
    let _ = sqlx::query("UPDATE build_jobs SET progress=20, message=$1, updated_at=now() WHERE id=$2")
        .bind(format!("gh:run={run_id}")).bind(id).execute(&st.pool).await;
    info!("build job {id}: run_id={run_id}");
    // 立刻问一次状态
    let _ = poll_run(st, id, run_id).await;
    Ok(())
}

fn parse_run_id(msg: &str) -> Option<i64> {
    msg.strip_prefix("gh:run=").and_then(|s| s.trim().parse::<i64>().ok())
}

/// 拼代理 URL：启用且有 host 时返回 Some
async fn build_proxy_url(pool: &sqlx::PgPool) -> Option<String> {
    use sqlx::Row;
    let row = sqlx::query(
        "SELECT proxy_enabled, proxy_scheme, proxy_host, proxy_port, proxy_user, proxy_pass FROM github_config ORDER BY id LIMIT 1",
    ).fetch_optional(pool).await.ok().flatten()?;
    let enabled: bool = row.try_get("proxy_enabled").unwrap_or(false);
    if !enabled { return None; }
    let scheme: String = row.try_get("proxy_scheme").unwrap_or_else(|_| "http".to_string());
    let host: String = row.try_get("proxy_host").unwrap_or_default();
    let port: i32 = row.try_get("proxy_port").unwrap_or(0);
    let user: String = row.try_get("proxy_user").unwrap_or_default();
    let pass_enc: String = row.try_get("proxy_pass").unwrap_or_default();
    if host.trim().is_empty() { return None; }
    let pass = crate::crypto::decrypt_password(&pass_enc);
    let auth = if user.is_empty() { String::new() } else { format!("{user}:{pass}@") };
    let sch = if scheme.is_empty() { "http".to_string() } else { scheme };
    Some(format!("{sch}://{auth}{host}:{port}"))
}

async fn poll_run(st: &crate::state::AppState, id: i64, run_id: i64) -> Result<(), String> {
    use sqlx::Row;
    let cfg = crate::gh_exec::load_cfg(&st.pool).await?;
    let proxy = build_proxy_url(&st.pool).await;
    let gh = crate::gh_exec::GhClient::new(crate::gh_exec::GhCfg {
        repo: cfg.repo.clone(), token: cfg.token.clone(), workflow: cfg.workflow.clone(),
    }, proxy.as_deref())?;

    let (status, conclusion) = gh.run_status(run_id).await?;
    let _ = sqlx::query("UPDATE build_jobs SET progress=40, updated_at=now() WHERE id=$1")
        .bind(id).execute(&st.pool).await;

    if status != "completed" {
        // 还在跑
        let _ = sqlx::query("UPDATE build_jobs SET message=$1, updated_at=now() WHERE id=$2")
            .bind(format!("gh:run={run_id} (github: {status})")).bind(id).execute(&st.pool).await;
        return Ok(());
    }

    if conclusion.as_deref() != Some("success") {
        let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
            .bind(format!("GitHub Actions 失败（{}）", conclusion.unwrap_or_default())).bind(id).execute(&st.pool).await;
        return Ok(());
    }

    // 下载 artifacts
    let arts = gh.list_artifacts(run_id).await?;
    if arts.is_empty() {
        let _ = sqlx::query("UPDATE build_jobs SET status='failed', message='GitHub Actions 成功但没有 artifact', updated_at=now() WHERE id=$1")
            .bind(id).execute(&st.pool).await;
        return Ok(());
    }
    let dir = format!("/app/data/artifacts/{id}");
    tokio::fs::create_dir_all(&dir).await.map_err(|e| format!("mkdir: {e}"))?;

    let mut items = Vec::new();
    for (aid, aname, _sz) in arts {
        let bytes = gh.download_artifact(aid).await?;
        let zpath = format!("{dir}/{aname}.zip");
        tokio::fs::write(&zpath, &bytes).await.map_err(|e| format!("write zip: {e}"))?;
        // 解压（用 unzip 命令；容器里有）
        let out = tokio::process::Command::new("unzip")
            .args(["-o", "-q", &zpath, "-d", &dir])
            .output().await.map_err(|e| format!("unzip: {e}"))?;
        if !out.status.success() {
            let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
                .bind(format!("解压 artifact 失败: {}", String::from_utf8_lossy(&out.stderr).chars().take(200).collect::<String>()))
                .bind(id).execute(&st.pool).await;
            return Ok(());
        }
        let _ = tokio::fs::remove_file(&zpath).await;
    }
    // 扫目录文件 → artifacts_json
    let mut rd = tokio::fs::read_dir(&dir).await.map_err(|e| format!("readdir: {e}"))?;
    while let Some(ent) = rd.next_entry().await.map_err(|e| format!("entry: {e}"))? {
        let path = ent.path();
        if path.is_dir() { continue; }
        if let Some(fname) = path.file_name().and_then(|s| s.to_str()).map(|s| s.to_string()) {
            if fname.ends_with(".zip") { continue; }
            let sz = ent.metadata().await.map(|m| m.len()).unwrap_or(0);
            items.push(serde_json::json!({ "name": fname, "path": path.to_string_lossy(), "size": sz }));
        }
    }
    if items.is_empty() {
        let _ = sqlx::query("UPDATE build_jobs SET status='failed', message='artifact 解压后无文件', updated_at=now() WHERE id=$1")
            .bind(id).execute(&st.pool).await;
        return Ok(());
    }
    let first_name = items[0].get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let first_path = items[0].get("path").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let total: i64 = items.iter().map(|x| x.get("size").and_then(|s| s.as_i64()).unwrap_or(0)).sum();
    let aj = serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string());

    sqlx::query("UPDATE build_jobs SET status='success', progress=100, message='构建完成', artifact_name=$1, artifact_path=$2, artifact_size=$3, artifacts_json=$4, updated_at=now() WHERE id=$5")
        .bind(&first_name).bind(&first_path).bind(total).bind(&aj).bind(id)
        .execute(&st.pool).await.map_err(|e| e.to_string())?;
    info!("build job {id}: success, {} artifacts", items.len());
    Ok(())
}
