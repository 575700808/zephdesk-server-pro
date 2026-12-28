import React, { useEffect, useRef, useState } from "react";

const TOTAL_SECONDS = 600; // 10 分钟倒计时

const STEPS = [
  "正在准备升级环境…",
  "正在校验镜像与源码…",
  "正在构建服务端镜像…",
  "正在切换镜像版本…",
  "正在重启服务…",
  "正在等待服务就绪…",
];

interface Branding {
  site_name?: string;
  logo_data?: string;
  primary_color?: string;
}

export interface UpgradeLockProps {
  kind: "hbbs" | "api";
  /** 本次升级任务 id（创建接口返回）—— 轮询必须按它匹配，不能用"最新同 kind" */
  jobId: number;
  startedAt: number;
  onDone: (ok: boolean, message: string) => void;
}

/** 全屏升级锁定动画（深蓝 · QNAP 风格） */
export default function UpgradeLockScreen({ kind, jobId, startedAt, onDone }: UpgradeLockProps) {
  const [elapsed, setElapsed] = useState(0);
  const [stepIdx, setStepIdx] = useState(0);
  const [netErr, setNetErr] = useState(false);
  const [brand, setBrand] = useState<Branding>({});
  const done = useRef(false);
  const onDoneRef = useRef(onDone);
  useEffect(() => { onDoneRef.current = onDone; }, [onDone]);

  useEffect(() => {
    fetch("/api/branding")
      .then((r) => r.json())
      .then((j) => { if (j?.code === 0 && j.data) setBrand(j.data); })
      .catch(() => {});
  }, []);

  useEffect(() => {
    const t = setInterval(() => {
      const e = Math.floor((Date.now() - startedAt) / 1000);
      setElapsed(e);
      setStepIdx(Math.min(STEPS.length - 1, Math.floor(e / (TOTAL_SECONDS / STEPS.length))));
      if (e >= TOTAL_SECONDS && !done.current) {
        done.current = true;
        onDoneRef.current(false, "超过 10 分钟仍未完成，请到任务列表查看");
      }
    }, 500);
    return () => clearInterval(t);
  }, [startedAt]);

  useEffect(() => {
    let alive = true;
    const poll = async () => {
      if (done.current) return;
      try {
        const r = await fetch(`/api/admin/server_upgrade/list`, {
          headers: { Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` },
        });
        if (!r.ok) throw new Error("bad status");
        const j = await r.json();
        if (!alive || done.current) return;
        setNetErr(false);
        const list: any[] = j?.data?.list || [];
        // 只认本次任务 id，避免"上一轮 success 立刻误判"
        const mine = jobId > 0 ? list.find((x) => Number(x.id) === Number(jobId)) : null;
        if (mine && mine.status === "success") { done.current = true; onDoneRef.current(true, mine.message || "升级成功"); return; }
        if (mine && mine.status === "failed") { done.current = true; onDoneRef.current(false, mine.message || "升级失败"); return; }
      } catch { if (alive) setNetErr(true); }
    };
    const t = setInterval(poll, 3000);
    poll();
    return () => { alive = false; clearInterval(t); };
  }, [kind, jobId]);

  const pct = Math.min(100, Math.round((elapsed / TOTAL_SECONDS) * 100));
  const remaining = Math.max(0, TOTAL_SECONDS - elapsed);
  const mm = String(Math.floor(remaining / 60)).padStart(2, "0");
  const ss = String(remaining % 60).padStart(2, "0");
  const siteName = brand.site_name || "ZephDesk Console";
  const logo = brand.logo_data || "/console/zephdesk_logo_48.png";
  const title = kind === "api" ? "正在升级 API 服务端" : "正在升级主程序 hbbs";

  const R = 88;
  const CIRC = 2 * Math.PI * R;

  return (
    <div
      style={{
        position: "fixed", inset: 0, zIndex: 9999,
        background: "linear-gradient(160deg, #0b1c2c 0%, #123a5a 55%, #0e2a44 100%)",
        display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center",
        color: "#e8f4ff",
        fontFamily: "-apple-system, 'Segoe UI', 'Microsoft YaHei', sans-serif",
        userSelect: "none",
      }}
    >
      {/* 顶部品牌 */}
      <div style={{ position: "absolute", top: 0, left: 0, right: 0, height: 56,
        display: "flex", alignItems: "center", gap: 10, padding: "0 22px" }}>
        <img src={logo} alt={siteName}
          style={{ width: 30, height: 30, borderRadius: 7, display: "block", objectFit: "contain" }} />
        <span style={{ fontSize: 15, fontWeight: 700, letterSpacing: 0.4 }}>{siteName}</span>
        <span style={{ flex: 1 }} />
        <span style={{ fontSize: 12, opacity: 0.5 }}>
          {kind === "api" ? "API 服务端升级" : "主程序升级"}
        </span>
      </div>

      {/* 圆环 */}
      <div style={{ position: "relative", width: 200, height: 200 }}>
        <svg width="200" height="200" viewBox="0 0 200 200" style={{ transform: "rotate(-90deg)" }}>
          <defs>
            <linearGradient id="ringGrad" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stopColor="#49c6ff" />
              <stop offset="100%" stopColor="#1f7ae0" />
            </linearGradient>
          </defs>
          <circle cx="100" cy="100" r="88" fill="none" stroke="rgba(255,255,255,0.12)" strokeWidth="10" />
          <circle cx="100" cy="100" r="88" fill="none"
            stroke="url(#ringGrad)" strokeWidth="10" strokeLinecap="round"
            strokeDasharray={`${CIRC}`} strokeDashoffset={`${CIRC * (1 - pct / 100)}`}
            style={{ transition: "stroke-dashoffset 0.5s linear" }} />
        </svg>
        <div style={{ position: "absolute", inset: 0, display: "flex", alignItems: "center", justifyContent: "center" }}>
          <svg width="74" height="74" viewBox="0 0 24 24" fill="none" stroke="#9ad8ff" strokeWidth="1.6"
            style={{ animation: "spin 2.4s linear infinite" }}>
            <path d="M12 3a9 9 0 1 0 9 9" strokeLinecap="round" />
            <path d="M12 3l3 3-3 3" strokeLinecap="round" strokeLinejoin="round" />
          </svg>
        </div>
      </div>

      <h2 style={{ marginTop: 36, marginBottom: 6, fontSize: 22, fontWeight: 600, letterSpacing: 1 }}>
        {title}
      </h2>
      <div style={{ fontSize: 14, opacity: 0.8, minHeight: 22 }}>{STEPS[stepIdx]}</div>

      <div style={{ marginTop: 26, fontSize: 15, opacity: 0.9 }}>
        预计还需 <b style={{ fontVariantNumeric: "tabular-nums", fontSize: 20 }}>{mm}:{ss}</b>
      </div>

      <div style={{ marginTop: 8, fontSize: 12, opacity: 0.55 }}>
        {netErr ? "服务正在重启，连接暂时中断…（正常现象）" : "请勿关闭此页面，升级完成后会自动跳转"}
      </div>

      <div style={{ marginTop: 4, fontSize: 12, opacity: 0.4 }}>
        进度 {pct}% · 已等待 {elapsed}s
      </div>

      <style>{`@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }`}</style>
    </div>
  );
}
