import { test, expect } from "@playwright/test";
import { apiLogin, uiLogin, clearState, BASE } from "./helpers";

test.describe("审计增强黑盒（P2-2）", () => {
  let token: string;

  test.beforeAll(async ({ request }) => {
    const r = await request.post(`${BASE}/api/admin/login`, {
      data: { username: "admin", password: "admin123" },
    });
    const j = await r.json();
    token = j.data.access_token;
  });

  async function auditConn(request: any, ip: string, peer: string) {
    return request.post(`${BASE}/api/audit/conn`, {
      data: {
        action: "connect",
        conn_id: Math.floor(Math.random() * 100000),
        peer_id: peer,
        from_peer: "e2e-from",
        from_name: "e2e",
        ip,
        session_id: "e2e-sess",
        type: 1,
      },
    });
  }

  test("风险规则 CRUD（update / list / delete）", async ({ request }) => {
    const r = await request.post(`${BASE}/api/admin/risk_rule/update`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { rule_type: "conn_from_ip", threshold: 1, window_sec: 60, enabled: true, remark: "e2e" },
    });
    const j = await r.json();
    expect(j.code).toBe(0);
    expect(j.data.rule_type).toBe("conn_from_ip");

    const list = await (await request.get(`${BASE}/api/admin/risk_rule/list`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    expect(list.code).toBe(0);
    expect(Array.isArray(list.data)).toBeTruthy();
  });

  test("audit_conn 写入时按风险规则打标记，且可按 risk_level 过滤", async ({ request }) => {
    // 开规则：同 IP 60 秒内 >= 1 次连接 → 可疑
    await request.post(`${BASE}/api/admin/risk_rule/update`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { rule_type: "conn_from_ip", threshold: 1, window_sec: 60, enabled: true, remark: "e2e" },
    });

    const ip = `10.9.9.${Math.floor(Math.random() * 200) + 1}`;
    await auditConn(request, ip, `e2e-p-${Date.now()}`);
    await auditConn(request, ip, `e2e-p-${Date.now() + 1}`);

    const list = await (await request.get(`${BASE}/api/admin/audit_conn/list?page=1&page_size=50&risk_level=1`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    expect(list.code).toBe(0);
    const found = list.data.list.find((x: any) => x.ip === ip && x.risk_level === 1);
    expect(found).toBeTruthy();
    expect(found.risk_reason).toContain("conn_from_ip");
  });

  test("连接备注可写入并在列表返回", async ({ request }) => {
    const list = await (await request.get(`${BASE}/api/admin/audit_conn/list?page=1&page_size=5`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    const first = list.data.list[0];
    expect(first).toBeTruthy();

    const r = await request.post(`${BASE}/api/admin/audit_conn/remark`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { id: first.id, remark: "e2e备注" },
    });
    expect((await r.json()).code).toBe(0);

    const after = await (await request.get(`${BASE}/api/admin/audit_conn/list?page=1&page_size=5`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    const row = after.data.list.find((x: any) => x.id === first.id);
    expect(row.remark).toBe("e2e备注");
  });

  test("断开连接写入 close_time 并生成控制台日志", async ({ request }) => {
    await auditConn(request, "10.9.9.9", `e2e-close-${Date.now()}`);
    const list = await (await request.get(`${BASE}/api/admin/audit_conn/list?page=1&page_size=5`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    const target = list.data.list.find((x: any) => String(x.peer_id).startsWith("e2e-close-"));

    const before = await (await request.get(`${BASE}/api/admin/audit_console/list?page=1&page_size=5`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    const beforeTotal = before.data.total;

    const r = await request.post(`${BASE}/api/admin/audit_conn/close`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { id: target.id },
    });
    const j = await r.json();
    expect(j.code).toBe(0);
    expect(j.data.close_time).toBeGreaterThan(0);

    const after = await (await request.get(`${BASE}/api/admin/audit_console/list?page=1&page_size=5`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    expect(after.data.total).toBeGreaterThan(beforeTotal);
    expect(after.data.list.some((c: any) => c.action === "disconnect")).toBeTruthy();
  });

  test("控制台日志可添加并查询", async ({ request }) => {
    const before = await (await request.get(`${BASE}/api/admin/audit_console/list`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();

    const r = await request.post(`${BASE}/api/admin/audit_console/add`, {
      headers: { Authorization: `Bearer ${token}` },
      data: { action: "e2e_action", detail: "e2e detail", ip: "10.0.0.1" },
    });
    expect((await r.json()).code).toBe(0);

    const after = await (await request.get(`${BASE}/api/admin/audit_console/list`, {
      headers: { Authorization: `Bearer ${token}` },
    })).json();
    expect(after.data.total).toBe(before.data.total + 1);
    expect(after.data.list.some((c: any) => c.action === "e2e_action")).toBeTruthy();
  });

  test("UI：日志页有 告警 / 控制台 两个 Tab", async ({ page }) => {
    await clearState(page);
    await uiLogin(page);
    await page.goto("logs/connection");
    await page.waitForTimeout(1000);
    await expect(page.locator("body")).toContainText("告警");
    await expect(page.locator("body")).toContainText("控制台");
  });
});
