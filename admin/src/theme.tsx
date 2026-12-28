import React, { createContext, useContext, useEffect, useMemo, useState, useCallback } from "react";
import { ConfigProvider, theme as antdTheme } from "antd";

export type ThemeMode = "dark" | "light" | "system";
type Resolved = "dark" | "light";

interface ThemeCtx {
  mode: ThemeMode;        // 用户选择：dark | light | system
  resolved: Resolved;     // 实际生效：dark | light（system 时跟随系统）
  setMode: (m: ThemeMode) => void;
  toggle: () => void;     // 在 dark/light 间切换（system 视为当前 resolved 的反面）
}

const Ctx = createContext<ThemeCtx>({
  mode: "system", resolved: "dark", setMode: () => {}, toggle: () => {},
});

export const useThemeMode = () => useContext(Ctx);

const STORAGE_KEY = "rd-theme";

function systemPrefersDark(): boolean {
  if (typeof window === "undefined" || !window.matchMedia) return false;
  return window.matchMedia("(prefers-color-scheme: dark)").matches;
}

export function ThemeProvider({ children }: { children: React.ReactNode }) {
  // 品牌主色（从 /api/branding 读；变了会更新 antd 的 colorPrimary）
  const [brandColor, setBrandColor] = useState<string>("");
  useEffect(() => {
    fetch("/api/branding").then(r => r.json()).then(j => {
      if (j && j.code === 0 && j.data && j.data.primary_color) setBrandColor(j.data.primary_color);
    }).catch(() => {});
  }, []);

  const [mode, setModeState] = useState<ThemeMode>(() => {
    const saved = typeof localStorage !== "undefined" ? localStorage.getItem(STORAGE_KEY) : null;
    if (saved === "light" || saved === "dark" || saved === "system") return saved;
    return "system"; // 默认跟随系统
  });

  const [sysDark, setSysDark] = useState<boolean>(() => systemPrefersDark());

  // 监听系统主题变化
  useEffect(() => {
    if (typeof window === "undefined" || !window.matchMedia) return;
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const handler = (e: MediaQueryListEvent) => setSysDark(e.matches);
    if (mq.addEventListener) mq.addEventListener("change", handler);
    else (mq as any).addListener(handler);
    return () => {
      if (mq.removeEventListener) mq.removeEventListener("change", handler);
      else (mq as any).removeListener(handler);
    };
  }, []);

  const resolved: Resolved = mode === "system" ? (sysDark ? "dark" : "light") : mode;

  const setMode = useCallback((m: ThemeMode) => {
    setModeState(m);
    try { localStorage.setItem(STORAGE_KEY, m); } catch {}
  }, []);

  const toggle = useCallback(() => {
    setMode(resolved === "dark" ? "light" : "dark");
  }, [resolved, setMode]);

  useEffect(() => {
    document.body.style.background = resolved === "dark" ? "#121a22" : "#f5f7fa";
    document.documentElement.classList.toggle("zd-dark", resolved === "dark");
    document.body.classList.toggle("zd-dark-scroll", resolved === "dark");
  }, [resolved]);

  const ctx = useMemo<ThemeCtx>(() => ({ mode, resolved, setMode, toggle }), [mode, resolved, setMode, toggle]);

  const isDark = resolved === "dark";

  return (
    <Ctx.Provider value={ctx}>
      <ConfigProvider
        button={{ autoInsertSpace: false }}
        theme={{
          algorithm: isDark ? antdTheme.darkAlgorithm : antdTheme.defaultAlgorithm,
          token: {
            borderRadius: 6,
            colorPrimary: brandColor || "#1677ff",
            ...(isDark
              ? { colorBgLayout: "#121a22", colorBgContainer: "#1a2430", colorBorderSecondary: "#263445" }
              : { colorBgLayout: "#f5f7fa", colorBorderSecondary: "#f0f0f0" }),
          },
        }}
      >
        {children}
      </ConfigProvider>
    </Ctx.Provider>
  );
}
