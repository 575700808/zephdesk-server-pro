//! SSH 执行：通过容器内的 sshpass + ssh 命令行连外部构建机（Windows / Linux）
//! 注意：容器镜像已安装 openssh-client + sshpass。

use std::process::Stdio;
use tokio::process::Command;

/// 构建机连接参数
#[derive(Clone, Debug)]
pub struct MachineConn {
    pub host: String,
    pub port: i32,
    pub username: String,
    pub password: String,
}

const SSH_OPTS: &[&str] = &[
    "-o", "StrictHostKeyChecking=no",
    "-o", "UserKnownHostsFile=/dev/null",
    "-o", "LogLevel=ERROR",
    "-o", "ConnectTimeout=10",
    "-o", "NumberOfPasswordPrompts=1",
];

/// 构造 ssh 命令行（密码走 sshpass -p；password 为空则用密钥/batch）
fn ssh_cmd(conn: &MachineConn, remote_cmd: &str) -> Command {
    let dest = format!("{}@{}", conn.username, conn.host);
    let mut c = Command::new("sshpass");
    c.arg("-p").arg(&conn.password);
    c.arg("ssh");
    for o in SSH_OPTS { c.arg(o); }
    c.arg("-p").arg(conn.port.to_string());
    c.arg(&dest);
    c.arg(remote_cmd);
    c.stdin(Stdio::null());
    c.stdout(Stdio::piped());
    c.stderr(Stdio::piped());
    c.kill_on_drop(true);
    c
}

/// 执行远端命令，返回 (exit_code, stdout, stderr)
pub async fn run(conn: &MachineConn, remote_cmd: &str, timeout_secs: u64) -> Result<(i32, String, String), String> {
    let fut = ssh_cmd(conn, remote_cmd).output();
    let out = tokio::time::timeout(std::time::Duration::from_secs(timeout_secs), fut)
        .await
        .map_err(|_| format!("执行超时（{}秒）", timeout_secs))?
        .map_err(|e| format!("启动 ssh 失败: {e}"))?;
    let code = out.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    Ok((code, stdout, stderr))
}

/// 测试连接：执行 echo 判断能否登录
pub async fn test_conn(conn: &MachineConn) -> Result<String, String> {
    if conn.host.is_empty() { return Err("构建机地址为空".into()); }
    if conn.username.is_empty() { return Err("构建机用户名为空".into()); }
    if conn.password.is_empty() { return Err("构建机密码为空".into()); }
    let (code, out, err) = run(conn, "echo ZEPHDESK_SSH_OK", 30).await?;
    if code == 0 && out.contains("ZEPHDESK_SSH_OK") {
        Ok("SSH 连通".to_string())
    } else {
        let detail = if err.trim().is_empty() { out.trim().to_string() } else { err.trim().to_string() };
        Err(format!("SSH 连接失败 (exit={}): {}", code, detail))
    }
}

/// 环境自检：检查构建工具链是否存在（Windows / Linux 通用，通过命令探测）
/// 返回「已装 / 缺失」列表文本
pub async fn check_env(conn: &MachineConn, kind: &str) -> Result<String, String> {
    let probe = if kind == "windows" {
        // Windows cmd：用 where 探测
        "where flutter 2>nul & where rustc 2>nul & where cargo 2>nul & where cl 2>nul & echo ===END==="
    } else {
        // Linux：构建在容器里做 → 只要求 docker + 构建镜像
        "which docker 2>/dev/null && docker images --format '{{.Repository}}:{{.Tag}}' 2>/dev/null | grep -E 'zephdesk-client-build-linux' | head -3; echo ===END==="
    };
    let (code, out, err) = run(conn, probe, 30).await?;
    if code < 0 {
        return Err(format!("SSH 执行失败: {}", err.trim()));
    }
    let mut lines: Vec<String> = out.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && l != "===END===").collect();
    if lines.is_empty() {
        lines.push("（未发现任何构建工具）".to_string());
    }
    Ok(lines.join("\n"))
}

/// 自动配置环境：把常用工具链目录以幂等方式追加到「用户级 PATH」
/// （Windows: HKCU\Environment 的 Path；Linux: ~/.bashrc）
/// 返回 (是否有变更, 说明)
pub async fn auto_config_env(conn: &MachineConn, kind: &str) -> Result<(bool, String), String> {
    if kind == "windows" {
        // 幂等：用 PowerShell 只当 Path 里没有该目录时才追加
        let ps = r#"powershell -NoProfile -Command "$p=[Environment]::GetEnvironmentVariable('Path','User'); if(-not $p){$p=''}; $dirs=@('C:\flutter\bin','C:\Users\Administrator\.cargo\bin'); $add=@(); foreach($d in $dirs){ if((Test-Path $d) -and ($p -notlike '*'+$d+'*')){ $add += $d } }; if($add.Count -gt 0){ $np = ($p.TrimEnd(';') + ';' + ($add -join ';')).TrimStart(';'); [Environment]::SetEnvironmentVariable('Path',$np,'User'); Write-Output ('ADDED:' + ($add -join ';')) } else { Write-Output 'NOCHANGE' }""#;
        let (code, out, err) = run(conn, ps, 60).await?;
        if code != 0 {
            return Err(format!("PATH 自动配置失败 (exit={}): {}", code, err.trim()));
        }
        let changed = out.contains("ADDED:");
        Ok((changed, out.trim().to_string()))
    } else {
        let sh = r#"sh -c 'for d in "$HOME/.cargo/bin" "/usr/local/flutter/bin"; do if [ -d "$d" ] && ! grep -q "$d" ~/.bashrc 2>/dev/null; then printf "export PATH=\"%s:\$PATH\"\n" "$d" >> ~/.bashrc; echo "ADDED:$d"; fi; done; echo DONE'"#;
        let (code, out, err) = run(conn, sh, 60).await?;
        if code != 0 {
            return Err(format!("PATH 自动配置失败 (exit={}): {}", code, err.trim()));
        }
        let changed = out.contains("ADDED:");
        Ok((changed, out.trim().to_string()))
    }
}
