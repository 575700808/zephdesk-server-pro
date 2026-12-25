import { test, expect } from "@playwright/test";
import { BASE, uiLogin, clearState } from "./helpers";

test.describe("SMTP 黑盒（P4-2）", () => {
  let token: string;

  test.beforeAll(async ({ request }) => {
    const r = await request.post(`${BASE}/api/admin/login`, {
      data: { username: "admin", password: "admin123" },
    });
    token = (await r.json()).data.access_token;
  });

  test("SMTP 配置：保存后 current 可读（密码不回显）", async ({ request }) => {
    const save = await (await request.post(`${BASE}/api/admin/smtp/save`, {
      headers: { Authorization: `Bearer ${token}` },
      data: {
        host: "smtp.example.com", port: 587,
        username: "u", password: "p", from_addr: "from@example.com", tls: true,
      },
    })).json();
    expect(save.code).toBe(0);

    const cur = await (await request.get(`${BASE}/api/admin/smtp/current`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    expect(cur.code).toBe(0);
    expect(cur.data.host).toBe("smtp.example.com");
    expect(cur.data.port).toBe(587);
    expect(cur.data.from_addr).toBe("from@example.com");
    expect(cur.data.password_set).toBe(true);
    // 不应回显密码明文
    expect(cur.data.password).toBeUndefined();
  });

  test("密码留空不修改已有密码", async ({ request }) => {
    await request.post(`${BASE}/api/admin/smtp/save`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { host: "smtp.example.com", port: 587, username: "u", password: "secret1", from_addr: "a@b.com", tls: true },
    });
    await request.post(`${BASE}/api/admin/smtp/save`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { host: "smtp.updated.com", port: 465, username: "u", password: "", from_addr: "a@b.com", tls: false },
    });
    const cur = await (await request.get(`${BASE}/api/admin/smtp/current`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    expect(cur.data.host).toBe("smtp.updated.com");
    expect(cur.data.port).toBe(465);
    expect(cur.data.password_set).toBe(true);   // 密码仍在
    expect(cur.data.tls).toBe(false);
  });

  test("host 为空 → 保存被拒", async ({ request }) => {
    const r = await (await request.post(`${BASE}/api/admin/smtp/save`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { host: "", port: 587 },
    })).json();
    expect(r.code).not.toBe(0);
  });

  test("test 发信：无有效 SMTP → 返回 SendFailed（不崩）", async ({ request }) => {
    await request.post(`${BASE}/api/admin/smtp/save`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { host: "localhost", port: 2525, username: "", password: "", from_addr: "a@b.com", tls: false },
    });
    const r = await (await request.post(`${BASE}/api/admin/smtp/test`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { to: "t@example.com" },
    })).json();
    // 发信失败（本地无 SMTP）—— 应返回失败但不是崩溃
    expect(r.code).not.toBe(0);
    expect(String(r.message)).toContain("SendFailed");
  });

  test("UI：Settings 页有「SMTP 邮件」卡片", async ({ page }) => {
    await clearState(page);
    await uiLogin(page);
    await page.goto("settings/server");
    await page.waitForTimeout(800);
    await expect(page.locator("body")).toContainText("SMTP");
  });
});
