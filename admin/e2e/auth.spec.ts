import { test, expect } from "@playwright/test";
import { ADMIN, uiLogin, clearState, apiLogin, BASE } from "./helpers";

test.describe("认证与路由守卫", () => {
  test.beforeEach(async ({ page }) => {
    await clearState(page);
  });

  test("未登录访问受保护页面 → 跳转到 /login", async ({ page }) => {
    await page.goto("devices");
    await expect(page).toHaveURL(/\/login/);
  });

  test("未登录访问 /users 也跳登录", async ({ page }) => {
    await page.goto("users");
    await expect(page).toHaveURL(/\/login/);
  });

  test("错误密码留在登录页并提示", async ({ page }) => {
    await page.goto("login");
    await page.locator('input[id="username"], input[autocomplete="username"]').first().fill(ADMIN.username);
    await page.locator('input[type="password"]').fill("wrong-password");
    await page.locator('button[type="submit"]').first().click();
    await expect(page).toHaveURL(/\/login/);
    await expect(page.locator(".ant-message")).toContainText(/密码|登录|错误|失败/i);
  });

  test("正确登录 → /welcome 且写入 token", async ({ page }) => {
    await uiLogin(page);
    const token = await page.evaluate(() => localStorage.getItem("rd-token"));
    expect(token).toBeTruthy();
    expect(token!.split(".").length).toBe(3); // JWT 三段
  });

  test("已登录访问 /login → 自动跳 /welcome", async ({ page }) => {
    await uiLogin(page);
    await page.goto("login");
    await expect(page).toHaveURL(/\/welcome/);
  });

  test("登出 → 回登录页、token 清空、再进受保护页被拦", async ({ page }) => {
    await uiLogin(page);
    await page.locator(".ant-avatar").first().click();
    await page.getByText("退出登录").click();
    await expect(page).toHaveURL(/\/login/);
    expect(await page.evaluate(() => localStorage.getItem("rd-token"))).toBeNull();
    await page.goto("devices");
    await expect(page).toHaveURL(/\/login/);
  });

  test("刷新后保持登录态（localStorage token 生效）", async ({ page }) => {
    await uiLogin(page);
    await page.reload();
    await expect(page).toHaveURL(/\/welcome/);
  });
});

test.describe("API 黑盒（认证）", () => {
  test("无 token 调用 /api/admin/user/list → 401", async ({ page }) => {
    const r = await page.request.get(`${BASE}/api/admin/user/list`);
    expect(r.status()).toBe(401);
  });

  test("伪造 token → 401", async ({ page }) => {
    const r = await page.request.get(`${BASE}/api/admin/user/list`, {
      headers: { Authorization: "Bearer fake.token.here" },
    });
    expect(r.status()).toBe(401);
  });

  test("正确登录拿到的 token 能访问接口", async ({ page }) => {
    const token = await apiLogin(page);
    const r = await page.request.get(`${BASE}/api/admin/user/list`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    expect(r.status()).toBe(200);
    const j = await r.json();
    expect(j.code).toBe(0);
    expect(Array.isArray(j.data.list)).toBe(true);
  });

  test("错误密码登录返回 code != 0", async ({ page }) => {
    const r = await page.request.post(`${BASE}/api/admin/login`, {
      data: { username: ADMIN.username, password: "nope" },
    });
    const j = await r.json();
    expect(j.code).not.toBe(0);
    expect(j.data).toBeFalsy();
  });

  test("登出后旧 token 失效（401）", async ({ page }) => {
    const token = await apiLogin(page);
    await page.request.post(`${BASE}/api/admin/logout`, {
      headers: { Authorization: `Bearer ${token}` },
      data: {},
    });
    const r = await page.request.get(`${BASE}/api/admin/user/list`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    // 证明：登出后应不可用
    expect(r.status()).toBeGreaterThanOrEqual(400);
  });
});
