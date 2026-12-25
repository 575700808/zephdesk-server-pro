import { test, expect } from "@playwright/test";
import { BASE, uiLogin, clearState } from "./helpers";

test.describe("策略 Strategy 黑盒（P3-1）", () => {
  let token: string;

  test.beforeAll(async ({ request }) => {
    const r = await request.post(`${BASE}/api/admin/login`, {
      data: { username: "admin", password: "admin123" },
    });
    token = (await r.json()).data.access_token;
  });

  test("创建策略 → 列表可查 → 更新 → 删除", async ({ request }) => {
    const name = `st-${Date.now()}`;
    const created = await (await request.post(`${BASE}/api/admin/strategy/create`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { name, content: '{"enable-audio":true}' },
    })).json();
    expect(created.code).toBe(0);
    const id = created.data.id;

    const list = await (await request.get(`${BASE}/api/admin/strategy/list?page_size=100`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    expect(list.data.list.some((x: any) => x.id === id)).toBeTruthy();

    const upd = await (await request.post(`${BASE}/api/admin/strategy/update`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { id, name, content: '{"enable-audio":false}' },
    })).json();
    expect(upd.code).toBe(0);
    expect(upd.data.content).toContain("false");

    const del = await (await request.post(`${BASE}/api/admin/strategy/delete`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { id },
    })).json();
    expect(del.code).toBe(0);
  });

  test("绑定到 peer → server-config 返回该策略 settings", async ({ request }) => {
    const peer = `p-${Date.now()}`;
    const created = await (await request.post(`${BASE}/api/admin/strategy/create`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { name: `s-${Date.now()}`, content: '{"enable-audio":true,"approve-mode":"password"}' },
    })).json();
    const sid = created.data.id;

    await request.post(`${BASE}/api/admin/strategy/bind`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { strategy_id: sid, peer_id: peer },
    });

    const sc = await (await request.post(`${BASE}/api/server-config`, {
      data: { peer_id: peer },
    })).json();
    expect(sc.code).toBe(0);
    expect(sc.data.settings["enable-audio"]).toBe(true);
    expect(sc.data.settings["approve-mode"]).toBe("password");

    // 清理：解绑 + 删策略
    const binds = await (await request.get(`${BASE}/api/admin/strategy/bindings?strategy_id=${sid}`, {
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
      data: { id: sid },
    });
  });

  test("优先级：设备策略 > 用户策略（合并）", async ({ request }) => {
    const peer = `p2-${Date.now()}`;
    // 用户策略：approve-mode=both, enable-file-transfer=false
    const s2 = await (await request.post(`${BASE}/api/admin/strategy/create`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { name: `u-${Date.now()}`, content: '{"approve-mode":"both","enable-file-transfer":false}' },
    })).json();
    await request.post(`${BASE}/api/admin/strategy/bind`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { strategy_id: s2.data.id, user_id: 1 },
    });
    // 设备策略：approve-mode=password, enable-audio=true
    const s1 = await (await request.post(`${BASE}/api/admin/strategy/create`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { name: `d-${Date.now()}`, content: '{"approve-mode":"password","enable-audio":true}' },
    })).json();
    await request.post(`${BASE}/api/admin/strategy/bind`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { strategy_id: s1.data.id, peer_id: peer },
    });

    const sc = await (await request.post(`${BASE}/api/server-config`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { peer_id: peer },
    })).json();
    // 设备策略优先：approve-mode 为 password（覆盖用户策略的 both）
    expect(sc.data.settings["approve-mode"]).toBe("password");
    expect(sc.data.settings["enable-audio"]).toBe(true);
    // 用户策略里独有的项保留
    expect(sc.data.settings["enable-file-transfer"]).toBe(false);

    // 清理
    for (const id of [s1.data.id, s2.data.id]) {
      const binds = await (await request.get(`${BASE}/api/admin/strategy/bindings?strategy_id=${id}`, {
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
        data: { id },
      });
    }
  });

  test("未绑定的 peer → 落到全局默认（含全局安全策略）", async ({ request }) => {
    // P3-2 起：全局默认层 peer_id='*' 生效，未绑定设备会拿到全局安全设置
    const sc = await (await request.post(`${BASE}/api/server-config`, {
      data: { peer_id: `nope-${Date.now()}` },
    })).json();
    expect(sc.code).toBe(0);
    // settings 应为对象；若存在全局安全策略，则包含 security.* 项
    expect(typeof sc.data.settings).toBe("object");
    const cur = await (await request.get(`${BASE}/api/admin/security/current`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    const globalContent = JSON.parse(cur.data.content || "{}");
    for (const k of Object.keys(globalContent)) {
      expect(sc.data.settings[k]).toEqual(globalContent[k]);
    }
  });

  test("UI：Strategies 页面可打开", async ({ page }) => {
    await clearState(page);
    await uiLogin(page);
    await page.goto("strategies");
    await page.waitForTimeout(1000);
    await expect(page.locator("body")).toContainText("策略");
  });
});
