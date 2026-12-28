import React from "react";
import { ThemeProvider } from "./theme";
import { I18nProvider } from "./i18n";
import { getToken } from "./services/api";
import { loadBranding } from "./services/branding";
import { history } from "@umijs/max";

export async function getInitialState() {
  loadBranding();
  return { token: getToken() };
}

export function rootContainer(container: React.ReactNode) {
  return (
    <ThemeProvider>
      <I18nProvider>{container}</I18nProvider>
    </ThemeProvider>
  );
}

// 路由守卫：没有 token 且不是登录页 → 跳登录
export function onRouteChange({ location }: { location: { pathname: string } }) {
  const token = getToken();
  const p = location.pathname.replace(/^\/console\/admin(?=\/|$)/, "").replace(/^\/admin(?=\/|$)/, "") || "/";
  if (!token && p !== "/login") {
    history.replace({ pathname: "/login" });
  }
  if (token && p === "/login") {
    history.replace({ pathname: "/welcome" });
  }
}
