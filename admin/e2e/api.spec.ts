import { test, expect } from "@playwright/test";
import { apiLogin, BASE } from "./helpers";

test.describe("API 黑盒（通用）", () => {
  let token: string;

  test.beforeAll(async ({ request }) => {
    const r = await request.post(`${BASE}/api/admin/login`, {
      data: { username: "admin", password: "admin123" },
    });
    const j = await r.json();
    token = j.data.access_token;
  });

  test("GET /api/version 返回 2.7", async ({ request }) => {
    const r = await request.get(`${BASE}/api/version`);
    const j = await r.json();
    expect(j.code).toBe(0);
    expect(j.data).toBe("2.7");
  });

  test("GET /web/ 返回 HTML 且注入了 custom-config", async ({ request }) => {
    const r = await request.get(`${BASE}/web/`);
    expect(r.status()).toBe(200);
    const html = await r.text();
    expect(html).toContain("custom-rendezvous-server");
    expect(html).toContain("relay-server");
  });

  test("分页参数 page_size 生效", async ({ request }) => {
    const r = await request.get(`${BASE}/api/admin/peer/list?page=1&page_size=1`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    const j = await r.json();
    expect(j.data.page_size).toBe(1);
    expect(j.data.list.length).toBeLessThanOrEqual(1);
  });

  test("未知路由返回 404（不崩）", async ({ request }) => {
    const r = await request.get(`${BASE}/api/admin/does-not-exist-xyz`);
    expect([401, 404]).toContain(r.status());
  });

  test("JSON 响应格式统一（code/message/data）", async ({ request }) => {
    const r = await request.get(`${BASE}/api/admin/config/server`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    const j = await r.json();
    expect(j).toHaveProperty("code");
    expect(j).toHaveProperty("message");
    expect(j).toHaveProperty("data");
  });
});
