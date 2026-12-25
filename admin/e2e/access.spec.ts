import { test, expect } from "@playwright/test";
import { BASE, uiLogin, clearState } from "./helpers";

test.describe("设备访问控制黑盒（P2-3）", () => {
  let token: string;

  test.beforeAll(async ({ request }) => {
    const r = await request.post(`${BASE}/api/admin/login`, {
      data: { username: "admin", password: "admin123" },
    });
    token = (await r.json()).data.access_token;
  });

  test("分配权限 → 列表可查 → 判定返回对应等级", async ({ request }) => {
    const peer = `p-${Date.now()}`;
    const r = await request.post(`${BASE}/api/admin/peer/permission/assign`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { peer_id: peer, user_id: 1, permission: 3, remark: "e2e" },
    });
    const j = await r.json();
    expect(j.code).toBe(0);
    expect(j.data.permission).toBe(3);

    const list = await (await request.get(`${BASE}/api/admin/peer/permission/list?peer_id=${peer}`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    expect(list.data.total).toBe(1);

    const check = await (await request.post(`${BASE}/api/admin/access_control/check`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { peer_id: peer, user_id: 1 },
    })).json();
    expect(check.data.permission).toBe(3);

    // 清理
    await request.post(`${BASE}/api/admin/peer/permission/revoke`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { id: j.data.id },
    });
  });

  test("撤销权限后判定回落到全局默认", async ({ request }) => {
    const peer = `p2-${Date.now()}`;
    const created = await (await request.post(`${BASE}/api/admin/peer/permission/assign`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { peer_id: peer, user_id: 99, permission: 1 },
    })).json();

    const afterRevoke = await (await request.post(`${BASE}/api/admin/peer/permission/revoke`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { id: created.data.id },
    })).json();
    expect(afterRevoke.code).toBe(0);

    const check = await (await request.post(`${BASE}/api/admin/access_control/check`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { peer_id: peer, user_id: 99 },
    })).json();
    expect([0, 2]).toContain(check.data.permission);
  });

  test("全局规则 allow_unassigned 可读写", async ({ request }) => {
    const r = await request.post(`${BASE}/api/admin/access_control/rules`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { rule_key: "allow_unassigned", rule_value: "true" },
    });
    expect((await r.json()).code).toBe(0);

    const rules = await (await request.get(`${BASE}/api/admin/access_control/rules`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    expect(rules.data.some((x: any) => x.rule_key === "allow_unassigned" && x.rule_value === "true")).toBeTruthy();

    // 未分配设备默认走全局=2
    const check = await (await request.post(`${BASE}/api/admin/access_control/check`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { peer_id: `unassigned-${Date.now()}`, user_id: 7 },
    })).json();
    expect(check.data.permission).toBe(2);
  });

  test("未分配设备在全局关闭时判定为 0", async ({ request }) => {
    await request.post(`${BASE}/api/admin/access_control/rules`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { rule_key: "allow_unassigned", rule_value: "false" },
    });
    const check = await (await request.post(`${BASE}/api/admin/access_control/check`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { peer_id: `unassigned-${Date.now()}`, user_id: 7 },
    })).json();
    expect(check.data.permission).toBe(0);
  });

  test("UI：Settings 页有「访问控制」卡片", async ({ page }) => {
    await clearState(page);
    await uiLogin(page);
    await page.goto("settings/server");
    await page.waitForTimeout(1000);
    await expect(page.locator("body")).toContainText("访问控制");
  });
});
