// 统一的 API 客户端：token 注入、401 跳登录、统一响应解包
import { history } from "@umijs/max";

const TOKEN_KEY = "rd-token";

export function getToken(): string {
  try { return localStorage.getItem(TOKEN_KEY) || ""; } catch { return ""; }
}
export function setToken(t: string) {
  try { localStorage.setItem(TOKEN_KEY, t); } catch {}
}
export function clearToken() {
  try { localStorage.removeItem(TOKEN_KEY); } catch {}
}

// 后端错误码 → 可读文案（前端英文环境也可读）
const ERR_TEXT_ZH: Record<string, string> = {
  UsernameOrPasswordError: "用户名或密码错误",
  UserDisabled: "该用户已被禁用",
  PleaseLoginFirst: "请先登录",
};
const ERR_TEXT_EN: Record<string, string> = {
  UsernameOrPasswordError: "Username or password is incorrect",
  UserDisabled: "This user is disabled",
  PleaseLoginFirst: "Please sign in first",
};

export function errText(code: string): string {
  let loc = "zh-CN";
  try { loc = localStorage.getItem("rd-locale") || "zh-CN"; } catch {}
  const t = loc.startsWith("en") ? ERR_TEXT_EN : ERR_TEXT_ZH;
  return t[code] || code;
}

export interface ApiResp<T = any> {
  code: number;
  message: string;
  data: T;
}

export async function request<T = any>(
  url: string,
  options: { method?: string; body?: any; headers?: Record<string, string> } = {}
): Promise<T> {
  const token = getToken();
  const headers: Record<string, string> = {
    "Content-Type": "application/json",
    ...(token ? { Authorization: `Bearer ${token}` } : {}),
    ...(options.headers || {}),
  };
  const resp = await fetch(url, {
    method: options.method || "GET",
    headers,
    body: options.body ? JSON.stringify(options.body) : undefined,
  });

  if (resp.status === 401) {
    clearToken();
    history.push("/login");
    throw new Error("未登录");
  }

  const json = (await resp.json()) as ApiResp<T>;
  if (json.code !== 0) {
    throw new Error(errText(json.message || "请求失败"));
  }
  return json.data;
}

export const api = {
  // ---- 认证 ----
  login: (username: string, password: string, otp?: string) =>
    request<{ access_token: string; user: any }>("/api/admin/login", {
      method: "POST",
      body: otp ? { username, password, otp } : { username, password },
    }),
  logout: () => request("/api/admin/logout", { method: "POST", body: {} }),
  current: () => request("/api/admin/user/current"),

  // ---- 用户 ----
  users: (p: any = {}) => request(`/api/admin/user/list?${qs(p)}`),
  userDetail: (id: number) => request(`/api/admin/user/detail/${id}`),
  userCreate: (b: any) => request("/api/admin/user/create", { method: "POST", body: b }),
  userUpdate: (b: any) => request("/api/admin/user/update", { method: "POST", body: b }),
  userDelete: (id: number) => request("/api/admin/user/delete", { method: "POST", body: { id } }),
  userChangePwd: (b: any) => request("/api/admin/user/changePwd", { method: "POST", body: b }),

  // ---- 分组 ----
  groups: (p: any = {}) => request(`/api/admin/group/list?${qs(p)}`),
  groupDetail: (id: number) => request(`/api/admin/group/detail/${id}`),
  groupCreate: (b: any) => request("/api/admin/group/create", { method: "POST", body: b }),
  groupUpdate: (b: any) => request("/api/admin/group/update", { method: "POST", body: b }),
  groupDelete: (id: number) => request("/api/admin/group/delete", { method: "POST", body: { id } }),

  deviceGroups: (p: any = {}) => request(`/api/admin/device_group/list?${qs(p)}`),
  deviceGroupCreate: (b: any) => request("/api/admin/device_group/create", { method: "POST", body: b }),
  deviceGroupUpdate: (b: any) => request("/api/admin/device_group/update", { method: "POST", body: b }),
  deviceGroupDelete: (id: number) => request("/api/admin/device_group/delete", { method: "POST", body: { id } }),

  // ---- 设备 ----
  peers: (p: any = {}) => request(`/api/admin/peer/list?${qs(p)}`),
  peerDetail: (id: string) => request(`/api/admin/peer/detail/${id}`),
  peerCreate: (b: any) => request("/api/admin/peer/create", { method: "POST", body: b }),
  peerUpdate: (b: any) => request("/api/admin/peer/update", { method: "POST", body: b }),
  peerDelete: (id: number) => request("/api/admin/peer/delete", { method: "POST", body: { id } }),

  // ---- 标签 ----
  tags: (p: any = {}) => request(`/api/admin/tag/list?${qs(p)}`),
  tagCreate: (b: any) => request("/api/admin/tag/create", { method: "POST", body: b }),
  tagUpdate: (b: any) => request("/api/admin/tag/update", { method: "POST", body: b }),
  tagDelete: (id: number) => request("/api/admin/tag/delete", { method: "POST", body: { id } }),

  // ---- 地址簿 ----
  addressBooks: (p: any = {}) => request(`/api/admin/address_book/list?${qs(p)}`),
  abCreate: (b: any) => request("/api/admin/address_book/create", { method: "POST", body: b }),
  abUpdate: (b: any) => request("/api/admin/address_book/update", { method: "POST", body: b }),
  abDelete: (id: number) => request("/api/admin/address_book/delete", { method: "POST", body: { id } }),
  abCollections: (p: any = {}) => request(`/api/admin/ab_collection/list?${qs(p)}`),
  abCollectionCreate: (b: any) => request("/api/admin/ab_collection/create", { method: "POST", body: b }),
  abCollectionUpdate: (b: any) => request("/api/admin/ab_collection/update", { method: "POST", body: b }),
  abCollectionDelete: (id: number) => request("/api/admin/ab_collection/delete", { method: "POST", body: { id } }),
  abCollectionShare: (b: any) => request("/api/admin/ab_collection/share", { method: "POST", body: b }),
  abCollectionUnshare: (id: number) => request("/api/admin/ab_collection/unshare", { method: "POST", body: { id } }),
  abCollectionRules: (p: any = {}) => request(`/api/admin/ab_collection/rules?${qs(p)}`),
  abTrash: (p: any = {}) => request(`/api/admin/ab_peers/trash?${qs(p)}`),
  abRestore: (id: number) => request("/api/admin/ab_peers/restore", { method: "POST", body: { id } }),

  // ---- 审计 / 日志 ----
  auditConn: (p: any = {}) => request(`/api/admin/audit_conn/list?${qs(p)}`),
  auditConnDelete: (id: number) => request("/api/admin/audit_conn/delete", { method: "POST", body: { id } }),
  auditConnRemark: (id: number, remark: string) => request("/api/admin/audit_conn/remark", { method: "POST", body: { id, remark } }),
  auditConnClose: (id: number) => request("/api/admin/audit_conn/close", { method: "POST", body: { id } }),
  auditConsole: (p: any = {}) => request(`/api/admin/audit_console/list?${qs(p)}`),
  consoleActivity: (p: any = {}) => request(`/api/admin/audit_console/activity?${qs(p)}`),
  welcomeStats: () => request(`/api/admin/welcome/stats`),
  auditConsoleAdd: (b: any) => request("/api/admin/audit_console/add", { method: "POST", body: b }),
  auditConsoleDelete: (id: number) => request("/api/admin/audit_console/delete", { method: "POST", body: { id } }),
  riskRules: () => request("/api/admin/risk_rule/list"),
  riskRuleUpdate: (b: any) => request("/api/admin/risk_rule/update", { method: "POST", body: b }),
  riskRuleDelete: (id: number) => request("/api/admin/risk_rule/delete", { method: "POST", body: { id } }),
  peerPermissionList: (p: any = {}) => request(`/api/admin/peer/permission/list?${qs(p)}`),
  peerPermissionAssign: (b: any) => request("/api/admin/peer/permission/assign", { method: "POST", body: b }),
  peerPermissionRevoke: (id: number) => request("/api/admin/peer/permission/revoke", { method: "POST", body: { id } }),
  accessControlRules: () => request("/api/admin/access_control/rules"),
  accessControlRuleSet: (b: any) => request("/api/admin/access_control/rules", { method: "POST", body: b }),
  accessControlCheck: (b: any) => request("/api/admin/access_control/check", { method: "POST", body: b }),
  strategies: (p: any = {}) => request(`/api/admin/strategy/list?${qs(p)}`),
  strategyCreate: (b: any) => request("/api/admin/strategy/create", { method: "POST", body: b }),
  strategyUpdate: (b: any) => request("/api/admin/strategy/update", { method: "POST", body: b }),
  strategyDelete: (id: number) => request("/api/admin/strategy/delete", { method: "POST", body: { id } }),
  strategyBind: (b: any) => request("/api/admin/strategy/bind", { method: "POST", body: b }),
  strategyUnbind: (id: number) => request("/api/admin/strategy/unbind", { method: "POST", body: { id } }),
  strategyBindings: (p: any = {}) => request(`/api/admin/strategy/bindings?${qs(p)}`),
  securityCurrent: () => request("/api/admin/security/current"),
  securitySave: (content: string) => request("/api/admin/security/save", { method: "POST", body: { content } }),
  twofaStatus: () => request("/api/admin/2fa/status"),
  twofaSetup: () => request("/api/admin/2fa/setup", { method: "POST", body: {} }),
  twofaEnable: (code: string) => request("/api/admin/2fa/enable", { method: "POST", body: { code } }),
  twofaDisable: (code: string) => request("/api/admin/2fa/disable", { method: "POST", body: { code } }),
  smtpCurrent: () => request("/api/admin/smtp/current"),
  smtpSave: (b: any) => request("/api/admin/smtp/save", { method: "POST", body: b }),
  smtpTest: (to: string) => request("/api/admin/smtp/test", { method: "POST", body: { to } }),
  oidcCurrent: () => request("/api/admin/oidc/current"),
  oidcSave: (b: any) => request("/api/admin/oidc/save", { method: "POST", body: b }),
  loginOptions: () => request("/api/login-options"),
  ldapCurrent: () => request("/api/admin/ldap/current"),
  ldapSave: (b: any) => request("/api/admin/ldap/save", { method: "POST", body: b }),
  auditFile: (p: any = {}) => request(`/api/admin/audit_file/list?${qs(p)}`),
  auditFileDelete: (id: number) => request("/api/admin/audit_file/delete", { method: "POST", body: { id } }),
  loginLogs: (p: any = {}) => request(`/api/admin/login_log/list?${qs(p)}`),
  userTokens: (p: any = {}) => request(`/api/admin/user_token/list?${qs(p)}`),
  loginLogDelete: (id: number) => request("/api/admin/login_log/delete", { method: "POST", body: { id } }),
  shareRecords: (p: any = {}) => request(`/api/admin/share_record/list?${qs(p)}`),

  // ---- 配置 ----
  configServer: () => request("/api/admin/config/server"),
  configApp: () => request("/api/admin/config/app"),
  // ---- P5-1 GitHub 设置 ----
  githubCurrent: () => request("/api/admin/github/current"),
  githubSave: (b: any) => request("/api/admin/github/save", { method: "POST", body: b }),
  githubGenSshKey: () => request("/api/admin/github/gen_ssh_key", { method: "POST", body: {} }),


  // ---- API Token (P2) ----
  apiTokens: (p: any = {}) => request(`/api/admin/api_token/list?${qs(p)}`),
  apiTokenCreate: (body: any) => request("/api/admin/api_token/create", { method: "POST", body }),
  apiTokenDelete: (id: number) => request("/api/admin/api_token/delete", { method: "POST", body: { id } }),
  apiTokenToggle: (id: number) => request("/api/admin/api_token/toggle", { method: "POST", body: { id } }),
};

function qs(obj: Record<string, any>): string {
  const p = new URLSearchParams();
  Object.entries(obj).forEach(([k, v]) => {
    if (v !== undefined && v !== null && v !== "") p.append(k, String(v));
  });
  return p.toString();
}
