import { Page, expect } from "@playwright/test";

export const ADMIN = { username: "admin", password: "admin123" };
export const BASE = process.env.BASE_URL || "http://127.0.0.1:5301";

/** 通过 API 登录拿到 token（绕过 UI，用于需要准备登录态的场景） */
export async function apiLogin(page: Page): Promise<string> {
  const resp = await page.request.post(`${BASE}/api/admin/login`, {
    data: ADMIN,
  });
  const json = await resp.json();
  if (json.code !== 0) throw new Error("apiLogin failed: " + JSON.stringify(json));
  return json.data.access_token as string;
}

/** 用 UI 登录（填表点登录，等跳到 welcome） */
export async function uiLogin(page: Page) {
  await page.goto("login");
  await page.locator('input[id="username"], input[autocomplete="username"]').first().fill(ADMIN.username);
  await page.locator('input[type="password"]').fill(ADMIN.password);
  await page.locator('button[type="submit"]').first().click();
  await expect(page).toHaveURL(/\/welcome/);
}

/** 清掉本地登录态（token / 主题 / 语言），让每个用例从干净状态开始 */
export async function clearState(page: Page) {
  await page.goto("login");
  await page.evaluate(() => {
    try { localStorage.clear(); } catch {}
  });
}

/** 断言页面没有 JS 报错，配合 page.on('pageerror') 收集 */
export function collectErrors(page: Page): string[] {
  const errs: string[] = [];
  page.on("pageerror", (e) => errs.push(String(e).slice(0, 300)));
  page.on("console", (m) => {
    if (m.type() === "error") errs.push("console: " + m.text().slice(0, 200));
  });
  return errs;
}

/** 通过 API 造一个 peer，返回 row_id（用于测试列表/删除） */
export async function createPeer(page: Page, token: string, id: string, alias = "e2e设备") {
  const resp = await page.request.post(`${BASE}/api/admin/peer/create`, {
    headers: { Authorization: `Bearer ${token}` },
    data: { id, alias },
  });
  const json = await resp.json();
  return json.data?.row_id as number;
}

/** 通过 API 删 peer */
export async function deletePeer(page: Page, token: string, rowId: number) {
  await page.request.post(`${BASE}/api/admin/peer/delete`, {
    headers: { Authorization: `Bearer ${token}` },
    data: { id: rowId },
  });
}
