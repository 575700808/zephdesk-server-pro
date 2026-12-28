use std::time::Duration;
use tracing::{info, warn};

/// 后台 worker：轮询 queued 状态的构建任务并执行。
/// - builder=local：SSH 到构建机（build_machines 表里 kind 匹配、enabled、取 is_active 优先）执行构建
/// - builder=github：目前留接口（打日志 + 置 failed 说明未配置），后续接 GitHub API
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
    let builder: String = row.try_get("builder").unwrap_or_else(|_| "local".to_string());
    let platform: String = row.get("platform");
    let source_pkg_id: i64 = row.try_get("source_pkg_id").unwrap_or(0);
    let brand_name: String = row.try_get("brand_name").unwrap_or_else(|_| "ZephDesk".to_string());

    // 置 running
    let _ = sqlx::query("UPDATE build_jobs SET status='running', progress=5, message='任务已开始', updated_at=now() WHERE id=$1")
        .bind(id).execute(&st.pool).await;

    if builder == "github" {
        let _ = sqlx::query("UPDATE build_jobs SET status='failed', message='GitHub Actions 尚未配置（接口已预留）', updated_at=now() WHERE id=$1")
            .bind(id).execute(&st.pool).await;
        info!("build job {id}: github builder not configured, marked failed");
        return Ok(());
    }

    // local：找构建机（按目标平台挑）
    //  windows → 只认 kind=windows
    //  linux   → 只认 kind=linux
    //  android → windows 或 linux 都行（都会装 SDK）
    let sql = match platform.as_str() {
        "windows" => "SELECT id, host, port, username, password, kind FROM build_machines WHERE enabled=true AND kind='windows' ORDER BY is_active DESC, id ASC LIMIT 1",
        "linux"   => "SELECT id, host, port, username, password, kind FROM build_machines WHERE enabled=true AND kind='linux' ORDER BY is_active DESC, id ASC LIMIT 1",
        "android" => "SELECT id, host, port, username, password, kind FROM build_machines WHERE enabled=true ORDER BY is_active DESC, id ASC LIMIT 1",
        _         => "SELECT id, host, port, username, password, kind FROM build_machines WHERE enabled=true ORDER BY is_active DESC, id ASC LIMIT 1",
    };
    let machine = sqlx::query(sql)
        .fetch_optional(&st.pool).await.map_err(|e| e.to_string())?;
    let Some(m) = machine else {
        let _ = sqlx::query("UPDATE build_jobs SET status='failed', message='未配置可用的构建机（请先在页面添加构建机并测试连接）', updated_at=now() WHERE id=$1")
            .bind(id).execute(&st.pool).await;
        warn!("build job {id}: no build machine configured");
        return Ok(());
    };
    let mhost: String = m.get("host");
    let mport: i32 = m.get("port");
    let muser: String = m.get("username");
    let mpass: String = crate::crypto::decrypt_password(&m.get::<String, _>("password"));
    let mkind: String = m.try_get("kind").unwrap_or_else(|_| "windows".to_string());

    let conn = crate::ssh_exec::MachineConn {
        host: mhost.clone(), port: mport, username: muser.clone(), password: mpass.clone(),
    };

    // 先测连通
    if let Err(e) = crate::ssh_exec::test_conn(&conn).await {
        let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
            .bind(format!("构建机连接失败: {e}")).bind(id).execute(&st.pool).await;
        return Ok(());
    }
    let _ = sqlx::query("UPDATE build_jobs SET progress=15, message='已连接构建机，搬运源码包', updated_at=now() WHERE id=$1")
        .bind(id).execute(&st.pool).await;

    // 判平台 vs 构建机类型（android 在 windows/linux 上都能编）
    let ok = match platform.as_str() {
        "windows" => mkind == "windows",
        "linux"   => mkind == "linux",
        "android" => mkind == "windows" || mkind == "linux",
        _         => false,
    };
    if !ok {
        let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
            .bind(format!("平台 {platform} 与构建机类型 {mkind} 不匹配")).bind(id).execute(&st.pool).await;
        return Ok(());
    }

    // 环境自检
    let mut env = match crate::ssh_exec::check_env(&conn, &mkind).await {
        Ok(t) => t,
        Err(e) => {
            let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
                .bind(format!("环境自检失败: {e}")).bind(id).execute(&st.pool).await;
            return Ok(());
        }
    };
    if still_missing_for(&platform, &env) {
        // 尝试自动配置环境（幂等追加 PATH），然后再复检一次
        let _ = sqlx::query("UPDATE build_jobs SET progress=20, message='环境缺工具链，尝试自动配置 PATH', updated_at=now() WHERE id=$1")
            .bind(id).execute(&st.pool).await;
        let cfg_res = crate::ssh_exec::auto_config_env(&conn, &mkind).await;
        let retry_env = match crate::ssh_exec::check_env(&conn, &mkind).await {
            Ok(t) => t,
            Err(e) => format!("复检失败: {e}"),
        };
        if still_missing_for(&platform, &retry_env) {
            let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
                .bind(format!("构建机缺少必备工具链（需要 flutter + rustc），自动配置结果: {:?}；自检: {retry_env}", cfg_res)).bind(id).execute(&st.pool).await;
            return Ok(());
        }
        env = retry_env;
    }
    let _ = sqlx::query("UPDATE build_jobs SET progress=25, message='构建机环境检查通过', updated_at=now() WHERE id=$1")
        .bind(id).execute(&st.pool).await;

    let _ = sqlx::query("UPDATE build_jobs SET progress=30, message='环境检查通过，开始构建（step 1/6）', updated_at=now() WHERE id=$1")
        .bind(id).execute(&st.pool).await;

    // 1.5) 源码包 → 构建机（按 source_pkg_id 取上传的 zip → scp → 解压到工作目录）
    let mut src_dir: Option<String> = None;
    if source_pkg_id > 0 {
        let _ = sqlx::query("UPDATE build_jobs SET progress=32, message='传源码包到构建机', updated_at=now() WHERE id=$1")
            .bind(id).execute(&st.pool).await;
        match transfer_source_pkg(&conn, &st.pool, &platform, source_pkg_id, id).await {
            Ok(d) => { src_dir = d; }
            Err(e) => {
                let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
                    .bind(format!("源码包传输失败: {e}")).bind(id).execute(&st.pool).await;
                return Ok(());
            }
        }
    }

    // 1) SSH 执行构建脚本（按平台选）
    let build_cmd = match platform.as_str() {
        "windows" => {
            let extra = match &src_dir {
                Some(d) => format!(" -Src \"{d}\""),
                None => String::new(),
            };
            format!("powershell -NoProfile -ExecutionPolicy Bypass -File C:\\src\\build_windows.ps1{extra}")
        }
        "android" => {
            let extra = match &src_dir {
                Some(d) => format!(" -Src \"{d}\""),
                None => String::new(),
            };
            format!("powershell -NoProfile -ExecutionPolicy Bypass -File C:\\src\\build_android.ps1{extra}")
        }
        "linux"   => {
            let extra = match &src_dir {
                Some(d) => format!("SRC={d} "),
                None => String::new(),
            };
            format!("{extra}BRAND_NAME=\"{brand_name}\" bash ~/build_linux.sh")
        }
        _ => {
            let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
                .bind(format!("不支持的平台: {platform}")).bind(id).execute(&st.pool).await;
            return Ok(());
        }
    };
    let (code, out, err) = match crate::ssh_exec::run(&conn, &build_cmd, 3600).await {
        Ok(x) => x,
        Err(e) => {
            let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
                .bind(format!("构建脚本执行失败: {e}")).bind(id).execute(&st.pool).await;
            return Ok(());
        }
    };
    let _ = sqlx::query("UPDATE build_jobs SET progress=80, message='构建完成，回收产物', updated_at=now() WHERE id=$1")
        .bind(id).execute(&st.pool).await;

    // 输出里找 "OK <path1>|<path2>|..."（兼容旧的单路径）
    let ok_line = out.lines()
        .find_map(|l| l.trim().strip_prefix("OK ").map(|p| p.trim().to_string()));
    let Some(ok_val) = ok_line else {
        let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, log=$2, updated_at=now() WHERE id=$3")
            .bind(format!("构建未产出（exit={code}）"))
            .bind(format!("stdout:\n{out}\nstderr:\n{err}"))
            .bind(id).execute(&st.pool).await;
        return Ok(());
    };
    let remotes: Vec<String> = ok_val.split('|').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();

    // 2) scp 拉回每个产物到 /app/data/artifacts/<id>/
    let data_dir = std::env::var("RD_DATA_DIR").unwrap_or_else(|_| "/app/data".to_string());
    let art_dir = format!("{}/artifacts/{}", data_dir, id);
    let _ = tokio::fs::create_dir_all(&art_dir).await;

    let mut arts: Vec<serde_json::Value> = Vec::new();
    let mut first_path = String::new();
    let mut first_name = String::new();
    let mut first_size: i64 = 0;

    for remote in &remotes {
        let remote_slash = remote.replace('\\', "/");
        let fname = remote_slash.rsplit('/').next().unwrap_or("artifact.bin").to_string();
        let local_path = format!("{}/{}", art_dir, fname);
        let scp_res = tokio::process::Command::new("sshpass")
            .arg("-p").arg(&conn.password)
            .arg("scp")
            .arg("-o").arg("StrictHostKeyChecking=no")
            .arg("-o").arg("UserKnownHostsFile=/dev/null")
            .arg("-o").arg("LogLevel=ERROR")
            .arg("-P").arg(conn.port.to_string())
            .arg(format!("{}@{}:{}", conn.username, conn.host, remote_slash))
            .arg(&local_path)
            .output().await;
        match scp_res {
            Ok(o) if o.status.success() => {
                let size = tokio::fs::metadata(&local_path).await.map(|m| m.len() as i64).unwrap_or(0);
                if first_path.is_empty() { first_path = local_path.clone(); first_name = fname.clone(); first_size = size; }
                arts.push(serde_json::json!({ "name": fname, "size": size, "path": local_path }));
            }
            Ok(o) => {
                let se = String::from_utf8_lossy(&o.stderr).to_string();
                let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, log=$2, updated_at=now() WHERE id=$3")
                    .bind(format!("产物回收失败({fname}): {}", se.trim()))
                    .bind(format!("stdout:\n{out}"))
                    .bind(id).execute(&st.pool).await;
                return Ok(());
            }
            Err(e) => {
                let _ = sqlx::query("UPDATE build_jobs SET status='failed', message=$1, updated_at=now() WHERE id=$2")
                    .bind(format!("scp 执行失败({fname}): {e}")).bind(id).execute(&st.pool).await;
                return Ok(());
            }
        }
    }

    let arts_json = serde_json::to_string(&arts).unwrap_or_else(|_| "[]".to_string());
    let _ = sqlx::query("UPDATE build_jobs SET status='success', progress=100, message='构建成功', artifact_path=$1, artifact_name=$2, artifact_size=$3, artifacts_json=$4, log=$5, updated_at=now() WHERE id=$6")
        .bind(&first_path).bind(&first_name).bind(first_size).bind(&arts_json).bind(out.trim()).bind(id)
        .execute(&st.pool).await;
    info!("build job {id}: success, {} artifacts", arts.len());
    Ok(())
}


/// 把上传的源码包（source_packages）传到构建机并解压。
/// 返回：解压后的源码目录（构建脚本用）
///  - linux:   ~/zd-build/<job_id>/rustdesk-<ver>
///  - windows: C:\src\zd-build\<job_id>\rustdesk-<ver>
async fn transfer_source_pkg(
    conn: &crate::ssh_exec::MachineConn,
    pool: &sqlx::PgPool,
    platform: &str,
    source_pkg_id: i64,
    job_id: i64,
) -> Result<Option<String>, String> {
    use sqlx::Row;
    let data_dir = std::env::var("RD_DATA_DIR").unwrap_or_else(|_| "/app/data".to_string());
    // 读 source_packages 里 zip 的路径
    let row = sqlx::query("SELECT path, filename, version FROM source_packages WHERE id=$1")
        .bind(source_pkg_id).fetch_optional(pool).await.map_err(|e| e.to_string())?;
    let Some(r) = row else {
        return Err(format!("source_packages 里找不到 id={source_pkg_id}"));
    };
    let local_path: String = r.get("path");
    let filename: String = r.get("filename");
    let version: String = r.try_get("version").unwrap_or_default();
    if local_path.is_empty() {
        return Err(format!("source_packages id={source_pkg_id} 没有已存文件（path 为空）"));
    }
    // 反解 /app/data/... 相对 data_dir（容器里 data_dir 就是 /app/data）
    let local = if local_path.starts_with(&data_dir) {
        local_path.clone()
    } else {
        format!("{data_dir}/{}", local_path.trim_start_matches('/'))
    };
    if !std::path::Path::new(&local).exists() {
        return Err(format!("源码包文件不存在: {local}"));
    }
    let is_win = platform == "windows";

    // 目标路径（按平台）
    let (remote_zip, work_root, ver_dir) = if is_win {
        (
            format!("C:\\src\\zd-src-{job_id}.zip"),
            format!("C:\\src\\zd-build\\{job_id}"),
            if version.is_empty() { "rustdesk".to_string() } else { format!("rustdesk-{version}") },
        )
    } else {
        (
            format!("/tmp/zd-src-{job_id}.zip"),
            format!("$HOME/zd-build/{job_id}"),
            if version.is_empty() { "rustdesk".to_string() } else { format!("rustdesk-{version}") },
        )
    };
    let remote_slash = remote_zip.replace('\\', "/");

    // 1) scp 上传 zip
    let scp = tokio::process::Command::new("sshpass")
        .arg("-p").arg(&conn.password)
        .arg("scp")
        .arg("-o").arg("StrictHostKeyChecking=no")
        .arg("-o").arg("UserKnownHostsFile=/dev/null")
        .arg("-o").arg("LogLevel=ERROR")
        .arg("-P").arg(conn.port.to_string())
        .arg(&local)
        .arg(format!("{}@{}:{}", conn.username, conn.host, remote_slash))
        .output().await.map_err(|e| format!("scp 启动失败: {e}"))?;
    if !scp.status.success() {
        return Err(format!("scp 上传源码失败: {}", String::from_utf8_lossy(&scp.stderr).trim()));
    }

    // 2) 解压到工作目录
    let cmd = if is_win {
        format!(
            "powershell -NoProfile -Command \"if(Test-Path '{w}'){{Remove-Item -Recurse -Force '{w}'}}; New-Item -ItemType Directory -Force -Path '{w}' | Out-Null; Expand-Archive -Path '{z}' -DestinationPath '{w}' -Force; Get-ChildItem '{w}' | Select-Object -First 3 Name | Out-String\"",
            w = work_root, z = remote_zip
        )
    } else {
        format!(
            "W={w} && rm -rf \"$W\" && mkdir -p \"$W\" && cd \"$W\" && (unzip -o -q {z} || python3 -c \"import zipfile; zipfile.ZipFile('{z}').extractall('.')\") && ls -1 \"$W\" | head -3",
            w = work_root, z = remote_zip
        )
    };
    let (code, out, err) = crate::ssh_exec::run(conn, &cmd, 600).await?;
    if code != 0 {
        return Err(format!("构建机解压源码失败 (exit={code}): {}", format!("{out}{err}").trim()));
    }

    // 3) 定位解压后的顶层目录（有时是 rustdesk-1.5.5/，有时平铺）
    let find_cmd = if is_win {
        format!("powershell -NoProfile -Command \"(Get-ChildItem '{w}' -Directory | Select-Object -First 1).FullName\"", w = work_root)
    } else {
        format!("ls -1d \"{w}\"/*/ 2>/dev/null | head -1", w = work_root)
    };
    let (_, fout, _) = crate::ssh_exec::run(conn, &find_cmd, 60).await?;
    let top = fout.trim().trim_end_matches(['\\', '/']).to_string();
    let final_dir = if top.is_empty() { work_root.clone() } else { top };
    info!("build job {job_id}: source pkg {source_pkg_id} -> {final_dir}");
    Ok(Some(final_dir))
}

fn still_missing(env_text: &str) -> bool {
    env_text.contains("未发现") || !(env_text.contains("flutter") && env_text.contains("rustc"))
}

/// 按平台判断「缺工具链」：
/// - windows/android：要 flutter + rustc
/// - linux：只要 docker + zephdesk-client-build-linux 镜像
fn still_missing_for(platform: &str, env_text: &str) -> bool {
    if platform == "linux" {
        return env_text.contains("未发现") || !env_text.contains("zephdesk-client-build-linux");
    }
    still_missing(env_text)
}
