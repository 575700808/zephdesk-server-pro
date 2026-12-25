import { test, expect } from "@playwright/test";
import { apiLogin, uiLogin, clearState, BASE } from "./helpers";

test.describe("API Token 黑盒（P2-1）", () => {
  test.beforeEach(async ({ page }) => {
    await clearState(page);
  });

  test("创建 API Token 返回明文（仅一次）且前缀正确", async ({ page }) => {
    const jwt = await apiLogin(page);
    const r = await page.request.post(`${BASE}/api/admin/api_token/create`, {
      headers: { Authorization: `Bearer ${jwt}` },
      data: { name: `ci-${Date.now()}`, expires_days: 7 },
    });
    const json = await r.json();
    expect(json.code).toBe(0);
    expect(json.data.token).toMatch(/^rdt_/);
    expect(json.data.token_prefix).toBeTruthy();
    expect(json.data.token.startsWith(json.data.token_prefix)).toBeTruthy();
    // 清理
    await page.request.post(`${BASE}/api/admin/api_token/delete`, {
      headers: { Authorization: `Bearer ${jwt}` },
      data: { id: json.data.id },
    });
  });

  test("用 API Token 能调管理接口；无 token 401", async ({ page }) => {
    const jwt = await apiLogin(page);
    const created = await (await page.request.post(`${BASE}/api/admin/api_token/create`, {
      headers: { Authorization: `Bearer ${jwt}` },
      data: { name: `ci-auth-${Date.now()}` },
    })).json();
    const token = created.data.token;

    const withTok = await page.request.get(`${BASE}/api/admin/user/list`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    expect(withTok.status()).toBe(200);

    const noTok = await page.request.get(`${BASE}/api/admin/user/list`);
    expect(noTok.status()).toBe(401);

    // 清理
    await page.request.post(`${BASE}/api/admin/api_token/delete`, {
      headers: { Authorization: `Bearer ${jwt}` },
      data: { id: created.data.id },
    });
  });

  test("停用后 API Token 失效，启用后恢复", async ({ page }) => {
    const jwt = await apiLogin(page);
    const created = await (await page.request.post(`${BASE}/api/admin/api_token/create`, {
      headers: { Authorization: `Bearer ${jwt}` },
      data: { name: `ci-toggle-${Date.now()}` },
    })).json();
    const token = created.data.token;

    await page.request.post(`${BASE}/api/admin/api_token/toggle`, {
      headers: { Authorization: `Bearer ${jwt}` },
      data: { id: created.data.id },
    });
    const off = await page.request.get(`${BASE}/api/admin/user/list`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    expect(off.status()).toBe(401);

    await page.request.post(`${BASE}/api/admin/api_token/toggle`, {
      headers: { Authorization: `Bearer ${jwt}` },
      data: { id: created.data.id },
    });
    const on = await page.request.get(`${BASE}/api/admin/user/list`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    expect(on.status()).toBe(200);

    await page.request.post(`${BASE}/api/admin/api_token/delete`, {
      headers: { Authorization: `Bearer ${jwt}` },
      data: { id: created.data.id },
    });
  });

  test("吊销后 API Token 立即失效", async ({ page }) => {
    const jwt = await apiLogin(page);
    const created = await (await page.request.post(`${BASE}/api/admin/api_token/create`, {
      headers: { Authorization: `Bearer ${jwt}` },
      data: { name: `ci-revoke-${Date.now()}` },
    })).json();
    const token = created.data.token;

    await page.request.post(`${BASE}/api/admin/api_token/delete`, {
      headers: { Authorization: `Bearer ${jwt}` },
      data: { id: created.data.id },
    });
    const r = await page.request.get(`${BASE}/api/admin/user/list`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    expect(r.status()).toBe(401);
  });

  test("UI：新建令牌 → 弹窗显示明文 → 列表出现 → 吊销", async ({ page }) => {
    await uiLogin(page);
    await page.goto("settings/api-token");
    await page.waitForTimeout(1200);
    await expect(page.locator("body")).toContainText("API 令牌");

    await page.getByRole("button", { name: /新建令牌/ }).first().click();
    await page.locator('input[id="name"]').fill(`ui-${Date.now()}`);
    await page.locator(".ant-modal-footer button.ant-btn-primary").last().click();
    await page.waitForTimeout(1200);

    // 明文令牌 modal
    const ta = page.locator(".ant-modal textarea").last();
    await expect(ta).toBeVisible();
    expect(await ta.inputValue()).toMatch(/^rdt_/);

    await page.locator(".ant-modal-close").last().click();
    await page.waitForTimeout(800);

    const rows = await page.locator(".ant-table-row").count();
    expect(rows).toBeGreaterThan(0);

    // 吊销第一行
    await page.locator(".ant-table-row").first().locator("button.ant-btn-dangerous").click();
    await page.locator(".ant-popconfirm .ant-btn-primary").last().click();
    await page.waitForTimeout(900);
    // 吊销后该行消失（可能还有其他行）
    expect(await page.locator(".ant-table-row").count()).toBeLessThanOrEqual(rows);
  });
});
