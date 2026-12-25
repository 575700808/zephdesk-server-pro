import { test, expect } from "@playwright/test";
import { ADMIN, uiLogin, clearState, apiLogin, BASE, createPeer, deletePeer } from "./helpers";

test.describe("Devices 黑盒", () => {
  test.beforeEach(async ({ page }) => {
    await clearState(page);
    await uiLogin(page);
    await page.goto("devices");
    await expect(page).toHaveURL(/\/devices/);
    await page.waitForLoadState("networkidle");
  });

  test("设备列表来自真实数据（非静态 mock）", async ({ page }) => {
    // 造一条设备，看是否出现在列表
    const token = await apiLogin(page);
    const id = "e2e" + Date.now();
    const rowId = await createPeer(page, token, id, "E2E设备");
    await page.reload();
    await page.waitForLoadState("networkidle");
    await expect(page.locator("body")).toContainText(id);
    await deletePeer(page, token, rowId);
  });

  test("搜索过滤：输入 ID 后只剩匹配项", async ({ page }) => {
    const token = await apiLogin(page);
    const id = "srch" + Date.now();
    const rowId = await createPeer(page, token, id, "搜索测试");
    await page.reload();
    await page.waitForLoadState("networkidle");
    await page.locator('input[placeholder="请输入"]').first().fill(id);
    await expect(page.locator("body")).toContainText(id);
    // 其他设备被过滤掉
    const rows = await page.locator(".ant-table-tbody tr").count();
    expect(rows).toBe(1);
    await deletePeer(page, token, rowId);
  });

  test("新增设备（UI 表单）→ 列表出现 → 删除", async ({ page }) => {
    const id = "ui" + Date.now();
    await page.locator("button").filter({ hasText: "新增" }).first().click();
    const dlg = page.locator(".ant-modal");
    await expect(dlg).toBeVisible();
    await dlg.locator('input[id="id"]').fill(id);
    await dlg.locator('input[id="alias"]').fill("UI新增设备");
    await dlg.locator('.ant-modal-footer button.ant-btn-primary').click();
    await expect(page.locator("body")).toContainText(id);
    // 删除
    await page.locator("tr").filter({ hasText: id }).locator("a").filter({ hasText: "删除" }).first().click();
    await page.locator(".ant-popconfirm .ant-btn-primary").last().click();
    await expect(page.locator("body")).not.toContainText(id);
  });

  test("新增设备：空 ID 提交被表单校验拦截", async ({ page }) => {
    await page.locator("button").filter({ hasText: "新增" }).first().click();
    const dlg = page.locator(".ant-modal");
    await dlg.locator('.ant-modal-footer button.ant-btn-primary').click();
    await expect(dlg.locator(".ant-form-item-explain-error")).toBeVisible();
    await expect(dlg).toBeVisible(); // 没关掉
    await page.locator(".ant-modal-close").first().click();
  });

  test("刷新页面后新增设备仍在（数据落库，非内存）", async ({ page }) => {
    const token = await apiLogin(page);
    const id = "persist" + Date.now();
    const rowId = await createPeer(page, token, id, "持久化测试");
    await page.reload();
    await page.waitForLoadState("networkidle");
    await expect(page.locator("body")).toContainText(id);
    await deletePeer(page, token, rowId);
  });

  test("在线/离线状态列存在且渲染为标签", async ({ page }) => {
    // 自给自足：先造一条设备，保证列表非空（不依赖库里残留数据）
    const token = await apiLogin(page);
    const id = "e2etag" + Date.now();
    const rowId = await createPeer(page, token, id, "E2E状态列");
    await page.reload();
    await page.waitForLoadState("networkidle");
    await expect(page.locator(".ant-tag").first()).toBeVisible();
    await deletePeer(page, token, rowId);
  });
});

test.describe("API 黑盒（Devices）", () => {
  test("peer 列表分页协议正确", async ({ page }) => {
    const token = await apiLogin(page);
    const r = await page.request.get(`${BASE}/api/admin/peer/list?page=1&page_size=1`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    const j = await r.json();
    expect(j.code).toBe(0);
    expect(j.data.list.length).toBeLessThanOrEqual(1);
    expect(typeof j.data.total).toBe("number");
  });

  test("peer 创建 + 删除（API 级）", async ({ page }) => {
    const token = await apiLogin(page);
    const id = "api" + Date.now();
    const rowId = await createPeer(page, token, id, "API设备");
    expect(rowId).toBeGreaterThan(0);
    const r = await page.request.get(`${BASE}/api/admin/peer/list?page=1&page_size=100`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    const j = await r.json();
    expect(j.data.list.some((p: any) => p.id === id)).toBeTruthy();
    await deletePeer(page, token, rowId);
    const r2 = await page.request.get(`${BASE}/api/admin/peer/list?page=1&page_size=100`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    const j2 = await r2.json();
    expect(j2.data.list.some((p: any) => p.id === id)).toBeFalsy();
  });
});
