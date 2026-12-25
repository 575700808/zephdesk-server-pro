import { test, expect } from "@playwright/test";
import { ADMIN, uiLogin, clearState, apiLogin, BASE } from "./helpers";

test.describe("Users 黑盒", () => {
  test.beforeEach(async ({ page }) => {
    await clearState(page);
    await uiLogin(page);
  });

  test("用户列表显示 admin", async ({ page }) => {
    await page.goto("users");
    await page.waitForLoadState("networkidle");
    await expect(page.locator("body")).toContainText("admin");
  });

  test("新增用户 → 列表出现 → 删除", async ({ page }) => {
    const name = "u" + Date.now();
    await page.goto("users");
    await page.waitForLoadState("networkidle");
    await page.locator("button").filter({ hasText: "新增" }).first().click();
    const dlg = page.locator(".ant-modal");
    await dlg.locator('input[id="username"]').fill(name);
    await dlg.locator('input[id="password"]').fill("pass123");
    await dlg.locator('.ant-modal-footer button.ant-btn-primary').click();
    await expect(page.locator("body")).toContainText(name);
    await page.locator("tr").filter({ hasText: name }).locator("a").filter({ hasText: "删除" }).first().click();
    await page.locator(".ant-popconfirm .ant-btn-primary").last().click();
    await expect(page.locator("body")).not.toContainText(name);
  });

  test("重复用户名应报错（后端唯一约束）", async ({ page }) => {
    const token = await apiLogin(page);
    const r = await page.request.post(`${BASE}/api/admin/user/create`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { username: "admin", password: "x" },
    });
    const j = await r.json();
    // 已存在 admin → 应失败（code != 0）或返回错误状态
    expect(j.code !== 0 || r.status() >= 400).toBeTruthy();
  });

  test("新增用户空用户名被表单校验拦截", async ({ page }) => {
    await page.goto("users");
    await page.waitForLoadState("networkidle");
    await page.locator("button").filter({ hasText: "新增" }).first().click();
    const dlg = page.locator(".ant-modal");
    await dlg.locator('.ant-modal-footer button.ant-btn-primary').click();
    await expect(dlg.locator(".ant-form-item-explain-error").first()).toBeVisible();
    await page.locator(".ant-modal-close").first().click();
  });
});

test.describe("API 黑盒（Users）", () => {
  test("用户列表接口返回 code=0 且有 list", async ({ page }) => {
    const token = await apiLogin(page);
    const r = await page.request.get(`${BASE}/api/admin/user/list?page=1&page_size=10`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    const j = await r.json();
    expect(j.code).toBe(0);
    expect(Array.isArray(j.data.list)).toBeTruthy();
    expect(j.data.list.length).toBeGreaterThan(0);
  });
});
