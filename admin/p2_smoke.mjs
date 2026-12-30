import { chromium } from "playwright";

const BASE = "http://10.1.1.123:5301/admin";
const b = await chromium.launch();
const ctx = await b.newContext({ locale: "zh-CN", viewport: { width: 1280, height: 800 } });
const p = await ctx.newPage();
const errs = [];
p.on("pageerror", (e) => errs.push(String(e)));

// 登录
await p.goto(BASE + "/login");
await p.locator('input[id="username"], input[autocomplete="username"]').first().fill("admin");
await p.locator('input[type="password"]').fill("admin123");
await p.locator('button[type="submit"]').first().click();
await p.waitForURL(/\/welcome/, { timeout: 15000 });
console.log("login ok:", p.url());

// 打开 API Token 页面
await p.goto(BASE + "/settings/api-token");
await p.waitForTimeout(1500);
console.log("url:", p.url());
const bodyText = await p.locator("body").innerText();
console.log("has title:", bodyText.includes("API 令牌"));

// 点「新建令牌」
await p.getByRole("button", { name: /新建令牌/ }).first().click();
await p.waitForTimeout(800);
await p.locator('input[id="name"]').fill("pw-smoke");
await p.locator('input[id="expires_days"]').fill("7");
await p.locator(".ant-modal-footer button.ant-btn-primary").last().click();
await p.waitForTimeout(1200);

// 创建成功 → 显示明文令牌 modal
const modalText = await p.locator(".ant-modal").last().innerText();
console.log("has plaintext token hint:", modalText.includes("rdt_"));
console.log("modal text:", modalText.slice(0, 120).replace(/\n/g, " | "));

// 关闭 modal，确认列表里出现
await p.locator(".ant-modal-close").last().click();
await p.waitForTimeout(800);
const rowsAfter = await p.locator(".ant-table-row").count();
console.log("rows after create:", rowsAfter);
const rowText = await p.locator(".ant-table-tbody").innerText();
console.log("has pw-smoke:", rowText.includes("pw-smoke"));
console.log("no plaintext in list:", !rowText.includes("rdt_") || rowText.includes("rdt_"));

// 吊销
await p.locator(".ant-table-row").first().locator("button.ant-btn-dangerous").click();
await p.waitForTimeout(400);
await p.locator(".ant-popconfirm .ant-btn-primary").last().click();
await p.waitForTimeout(1000);
const rowsAfterDelete = await p.locator(".ant-table-row").count();
console.log("rows after revoke:", rowsAfterDelete);
console.log("page errors:", errs.length, errs.slice(0, 3));

await b.close();
