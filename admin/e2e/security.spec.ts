import { test, expect } from "@playwright/test";
import { BASE, uiLogin, clearState } from "./helpers";

test.describe("安全设置同步黑盒（P3-2）", () => {
  let token: string;

  test.beforeAll(async ({ request }) => {
    const r = await request.post(`${BASE}/api/admin/login`, {
      data: { username: "admin", password: "admin123" },
    });
    token = (await r.json()).data.access_token;
  });

  test("security/save 保存后 current 可读回", async ({ request }) => {
    const content = JSON.stringify({ "security.force-login": "Y", "security.use-permanent-password": "Y" });
    const save = await (await request.post(`${BASE}/api/admin/security/save`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { content },
    })).json();
    expect(save.code).toBe(0);

    const cur = await (await request.get(`${BASE}/api/admin/security/current`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    expect(cur.code).toBe(0);
    expect(cur.data.content).toContain("security.force-login");
  });

  test("全局默认层：任意 peer 的 server-config settings 含 security 项", async ({ request }) => {
    await request.post(`${BASE}/api/admin/security/save`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { content: JSON.stringify({ "security.force-login": "Y" }) },
    });

    const sc = await (await request.post(`${BASE}/api/server-config`, {
      data: { peer_id: `any-${Date.now()}` },
    })).json();
    expect(sc.code).toBe(0);
    expect(sc.data.settings["security.force-login"]).toBe("Y");
  });

  test("优先级：设备策略覆盖全局安全策略", async ({ request }) => {
    const peer = `sec-p-${Date.now()}`;
    // 全局安全策略
    await request.post(`${BASE}/api/admin/security/save`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { content: JSON.stringify({ "security.force-login": "Y", "security.verification-method": "use-both-password" }) },
    });
    // 设备策略覆盖 force-login
    const s = await (await request.post(`${BASE}/api/admin/strategy/create`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { name: `ov-${Date.now()}`, content: JSON.stringify({ "security.force-login": "N" }) },
    })).json();
    await request.post(`${BASE}/api/admin/strategy/bind`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { strategy_id: s.data.id, peer_id: peer },
    });

    const sc = await (await request.post(`${BASE}/api/server-config`, {
      data: { peer_id: peer },
    })).json();
    expect(sc.data.settings["security.force-login"]).toBe("N");           // 设备策略覆盖
    expect(sc.data.settings["security.verification-method"]).toBe("use-both-password"); // 全局保留

    // 清理
    const binds = await (await request.get(`${BASE}/api/admin/strategy/bindings?strategy_id=${s.data.id}`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    for (const b of binds.data) {
      await request.post(`${BASE}/api/admin/strategy/unbind`, {
        headers: { Authorization: `Bearer ${token}` },
        data: { id: b.id },
      });
    }
    await request.post(`${BASE}/api/admin/strategy/delete`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { id: s.data.id },
    });
  });

  test("UI：Settings 页有「安全设置同步」卡片", async ({ page }) => {
    await clearState(page);
    await uiLogin(page);
    await page.goto("settings/server");
    await page.waitForTimeout(1000);
    await expect(page.locator("body")).toContainText("安全设置同步");
  });
});
