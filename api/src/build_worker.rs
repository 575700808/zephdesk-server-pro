use std::time::Duration;
use tracing::{info, warn};

/// 后台 worker：轮询 queued 状态的构建任务并执行。
/// - P5-1：统一走 GitHub Actions（本地构建机已下线；builder=local 的任务直接置 failed）
/// - builder=github：待接入 workflow_dispatch → 轮询 → 下载 artifact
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

async fn tick(st: &crate::state::AppState) -> Result<(), String> {
    use sqlx::Row;

    // 一次最多取 1 个 queued 任务（串行执行）
    let row = sqlx::query(
        "SELECT id, brand_name, platform, builder, host, key, api_server, relay_server, source_pkg_id FROM build_jobs WHERE status='queued' ORDER BY id ASC LIMIT 1",
    ).fetch_optional(&st.pool).await.map_err(|e| e.to_string())?;
    let Some(row) = row else { return Ok(()) };
    let id: i64 = row.get("id");
    let builder: String = row.try_get("builder").unwrap_or_else(|_| "github".to_string());

    // 置 running
    let _ = sqlx::query("UPDATE build_jobs SET status='running', progress=5, message='任务已开始', updated_at=now() WHERE id=$1")
        .bind(id).execute(&st.pool).await;

    // P5-1：统一走 GitHub Actions（本地构建机已下线）
    if builder != "github" {
        let _ = sqlx::query("UPDATE build_jobs SET status='failed', message='本地构建已下线，请使用 GitHub Actions 构建', updated_at=now() WHERE id=$1")
            .bind(id).execute(&st.pool).await;
        info!("build job {id}: builder={builder} not supported (local build retired)");
        return Ok(());
    }

    let _ = sqlx::query("UPDATE build_jobs SET status='failed', message='GitHub Actions 尚未接完（配置已可存，workflow_dispatch 待接入）', updated_at=now() WHERE id=$1")
        .bind(id).execute(&st.pool).await;
    info!("build job {id}: github builder pending");
    Ok(())
}
