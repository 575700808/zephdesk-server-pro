import { test, expect } from "@playwright/test";
import { createHmac } from "node:crypto";
import { BASE, uiLogin, clearState } from "./helpers";

// 计算 TOTP（与后端 totp.rs 一致：HMAC-SHA1，30 秒周期）
function totpFromSecret(secret: string): string {
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
  let bits = "";
  for (const ch of secret) {
    const v = alphabet.indexOf(ch);
    if (v >= 0) bits += v.toString(2).padStart(5, "0");
  }
  const key = new Uint8Array(Math.floor(bits.length / 8));
  for (let i = 0; i < key.length; i++) key[i] = parseInt(bits.slice(i * 8, i * 8 + 8), 2);

  const counter = BigInt(Math.floor(Date.now() / 1000 / 30));
  const buf = new Uint8Array(8);
  for (let i = 7; i >= 0; i--) { buf[i] = Number(counter & 0xffn); }
  let c = counter;
  for (let i = 7; i >= 0; i--) { buf[i] = Number(c & 0xffn); c >>= 8n; }

  // HMAC-SHA1
  const h = createHmac("sha1", Buffer.from(key)).update(Buffer.from(buf)).digest();
  const off = h[19] & 0x0f;
  const code = ((h[off] & 0x7f) << 24 | h[off + 1] << 16 | h[off + 2] << 8 | h[off + 3]) >>> 0;
  return String(code % 1000000).padStart(6, "0");
}

test.describe("2FA 黑盒（P4-1）", () => {
  let token: string;

  test.beforeAll(async ({ request }) => {
    const r = await request.post(`${BASE}/api/admin/login`, {
      data: { username: "admin", password: "admin123" },
    });
    token = (await r.json()).data.access_token;
  });

  test("2FA status 默认未开启", async ({ request }) => {
    const r = await (await request.get(`${BASE}/api/admin/2fa/status`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    expect(r.code).toBe(0);
    expect(r.data.enabled).toBe(false);
  });

  test("setup 返回 secret + otpauth；enable 需正确 TOTP 码", async ({ request }) => {
    const setup = await (await request.post(`${BASE}/api/admin/2fa/setup`, {
      headers: { Authorization: `Bearer ${token}` },
      data: {},
    })).json();
    expect(setup.code).toBe(0);
    const secret = setup.data.secret;
    expect(secret).toBeTruthy();
    expect(setup.data.otpauth).toContain("otpauth://totp/");

    // 错码 → invalid
    const bad = await (await request.post(`${BASE}/api/admin/2fa/enable`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { code: "000000" },
    })).json();
    expect(bad.code).not.toBe(0);

    // 正确码 → 启用 + 返回 6 个备用码
    const ok = await (await request.post(`${BASE}/api/admin/2fa/enable`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { code: totpFromSecret(secret) },
    })).json();
    expect(ok.code).toBe(0);
    expect(ok.data.enabled).toBe(true);
    expect(ok.data.backup_codes.length).toBe(6);

    // 状态已开启
    const st = await (await request.get(`${BASE}/api/admin/2fa/status`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    expect(st.data.enabled).toBe(true);

    // 关闭（带正确码）
    const off = await (await request.post(`${BASE}/api/admin/2fa/disable`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { code: totpFromSecret(secret) },
    })).json();
    expect(off.code).toBe(0);
    expect(off.data.enabled).toBe(false);
  });

  test("启用 2FA 后登录需 otp：无 otp 返回 Need2FA，正确 otp 203 有 token", async ({ request }) => {
    const setup = await (await request.post(`${BASE}/api/admin/2fa/setup`, {
      headers: { Authorization: `Bearer ${token}` },
      data: {},
    })).json();
    const secret = setup.data.secret;
    await request.post(`${BASE}/api/admin/2fa/enable`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { code: totpFromSecret(secret) },
    });

    // 无 otp
    const noOtp = await request.post(`${BASE}/api/admin/login`, {
      data: { username: "admin", password: "admin123" },
    });
    expect(noOtp.status()).toBe(401);
    expect((await noOtp.json()).message).toBe("Need2FA");

    // 正确 otp
    const withOtp = await (await request.post(`${BASE}/api/admin/login`, {
      data: { username: "admin", password: "admin123", otp: totpFromSecret(secret) },
    })).json();
    expect(withOtp.code).toBe(0);
    expect(withOtp.data.access_token).toBeTruthy();

    // 错 otp → InvalidOtp
    const badOtp = await (await request.post(`${BASE}/api/admin/login`, {
      data: { username: "admin", password: "admin123", otp: "000000" },
    })).json();
    expect(badOtp.code).not.toBe(0);
    expect(badOtp.message).toBe("InvalidOtp");

    // 清理：关闭 2FA
    const tok = withOtp.data.access_token;
    await request.post(`${BASE}/api/admin/2fa/disable`, {
      headers: { Authorization: `Bearer ${tok}` },
      data: { code: totpFromSecret(secret) },
    });
  });

  test("备用码一次性有效", async ({ request }) => {
    const setup = await (await request.post(`${BASE}/api/admin/2fa/setup`, {
      headers: { Authorization: `Bearer ${token}` },
      data: {},
    })).json();
    const secret = setup.data.secret;
    const en = await (await request.post(`${BASE}/api/admin/2fa/enable`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { code: totpFromSecret(secret) },
    })).json();
    const code = en.data.backup_codes[0];

    const login1 = await (await request.post(`${BASE}/api/admin/login`, {
      data: { username: "admin", password: "admin123", otp: code },
    })).json();
    expect(login1.code).toBe(0);

    const login2 = await (await request.post(`${BASE}/api/admin/login`, {
      data: { username: "admin", password: "admin123", otp: code },
    })).json();
    expect(login2.code).not.toBe(0);

    // 清理
    const tok = login1.data.access_token;
    await request.post(`${BASE}/api/admin/2fa/disable`, {
      headers: { Authorization: `Bearer ${tok}` },
      data: { code: totpFromSecret(secret) },
    });
  });

  test("UI：Settings 页有「两步验证」入口", async ({ page }) => {
    await clearState(page);
    await uiLogin(page);
    await page.goto("settings/server");
    await page.waitForTimeout(800);
    const body = await page.locator("body").innerText();
    expect(body).toContain("两步验证");
  });
});
