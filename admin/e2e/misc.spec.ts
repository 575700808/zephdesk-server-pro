import { test, expect } from "@playwright/test";
import { uiLogin, clearState, apiLogin, BASE } from "./helpers";

test.describe("Groups 黑盒", () => {
  test.beforeEach(async ({ page }) => {
    await clearState(page);
    await uiLogin(page);
    await page.goto("groups");
    await page.waitForLoadState("networkidle");
  });

  test("用户组 / 设备组 切换", async ({ page }) => {
    await expect(page.locator(".ant-segmented")).toBeVisible();
    await page.getByText("设备组").click();
    await page.waitForTimeout(600);
    // 切换后不报错，仍显示表头
    await expect(page.locator(".ant-table")).toBeVisible();
  });

  test("新增用户组 → 列表出现 → 删除", async ({ page }) => {
    const name = "G" + Date.now();
    await page.locator("button").filter({ hasText: "新增" }).first().click();
    const dlg = page.locator(".ant-modal");
    await dlg.locator('input[id="name"]').fill(name);
    await dlg.locator('.ant-modal-footer button.ant-btn-primary').click();
    await expect(page.locator("body")).toContainText(name);
    await page.locator("tr").filter({ hasText: name }).locator("a").filter({ hasText: "删除" }).first().click();
    await page.locator(".ant-popconfirm .ant-btn-primary").last().click();
    await expect(page.locator("body")).not.toContainText(name);
  });
});

test.describe("Language 黑盒（中英双语）", () => {
  test.beforeEach(async ({ page }) => {
    await clearState(page);
  });

  test("登录页切英文：按钮/占位符变英文", async ({ page }) => {
    await page.goto("login");
    await page.waitForLoadState("networkidle");
    // 初始中文
    await expect(page.locator("button[type=submit]")).toContainText("登录");
    await page.locator(".anticon-global").first().click();
    await page.getByText("English").click();
    await page.waitForTimeout(500);
    await expect(page.locator("button[type=submit]")).toContainText("Sign in");
    await expect(page.locator('input[type="password"]')).toHaveAttribute("placeholder", /Password/i);
  });

  test("登录后切英文：菜单/表头/按钮都变英文", async ({ page }) => {
    await uiLogin(page);
    await page.goto("users");
    await page.waitForLoadState("networkidle");
    await page.locator(".anticon-global").first().click();
    await page.getByText("English").click();
    await page.waitForTimeout(800);
    const body = await page.locator("body").innerText();
    expect(body).toContain("Username");
    expect(body).toContain("Users");
    // 按钮 Add（翻译）
    expect(body).toContain("Add");
  });

  test("语言选择持久化（刷新后仍英文）", async ({ page }) => {
    await page.goto("login");
    await page.waitForLoadState("networkidle");
    await page.locator(".anticon-global").first().click();
    await page.getByText("English").click();
    await page.waitForTimeout(400);
    await page.reload();
    await page.waitForLoadState("networkidle");
    await expect(page.locator("button[type=submit]")).toContainText("Sign in");
  });
});

test.describe("Theme 黑盒（深/浅/系统）", () => {
  test.beforeEach(async ({ page }) => {
    await clearState(page);
  });

  test("主题三态：深色 / 浅色 / 跟随系统 存在", async ({ page }) => {
    await page.goto("login");
    await page.waitForLoadState("networkidle");
    // 打开主题菜单
    const themeBtn = page.locator(".anticon-desktop, .anticon-sun, .anticon-moon").first();
    await themeBtn.click();
    await page.waitForTimeout(400);
    for (const label of ["深色", "浅色", "跟随系统"]) {
      await expect(page.getByText(label).first()).toBeVisible();
    }
  });

  test("切浅色：localStorage=light 且背景变浅", async ({ page }) => {
    await page.goto("login");
    await page.waitForLoadState("networkidle");
    const themeBtn = page.locator(".anticon-desktop, .anticon-sun, .anticon-moon").first();
    await themeBtn.click();
    await page.getByText("浅色").click();
    await page.waitForTimeout(600);
    expect(await page.evaluate(() => localStorage.getItem("rd-theme"))).toBe("light");
    const bg = await page.evaluate(() => getComputedStyle(document.body).backgroundColor);
    // light 模式 body 背景趋近 #f5f7fa (r,g,b 都 > 200)
    const m = bg.match(/\d+/g)?.map(Number) || [];
    expect(m[0]).toBeGreaterThan(200);
  });

  test("切深色：localStorage=dark", async ({ page }) => {
    await page.goto("login");
    await page.waitForLoadState("networkidle");
    const themeBtn = page.locator(".anticon-desktop, .anticon-sun, .anticon-moon").first();
    await themeBtn.click();
    await page.getByText("深色").click();
    await page.waitForTimeout(600);
    expect(await page.evaluate(() => localStorage.getItem("rd-theme"))).toBe("dark");
  });

  test("跟随系统：system 持久化 + resolved 跟随 prefers-color-scheme", async ({ page, browser }) => {
    const ctx = await browser.newContext({ colorScheme: "dark", locale: "zh-CN" });
    const p = await ctx.newPage();
    await p.goto("/login");
    await p.evaluate(() => localStorage.setItem("rd-theme", "system"));
    await p.reload();
    await p.waitForLoadState("networkidle");
    // system + 系统深色 → 背景应偏暗
    const bg = await p.evaluate(() => getComputedStyle(document.body).backgroundColor);
    const m = bg.match(/\d+/g)?.map(Number) || [];
    expect(m[0]).toBeLessThan(80);
    await ctx.close();
  });
});

test.describe("移动端黑盒（390x844）", () => {
  test.use({ viewport: { width: 390, height: 844 } });

  test("手机端：顶部有汉堡按钮，点击打开抽屉菜单", async ({ page }) => {
    await clearState(page);
    await uiLogin(page);
    await expect(page.locator(".anticon-menu-unfold")).toBeVisible();
    await page.locator(".anticon-menu-unfold").first().click();
    await expect(page.locator(".ant-drawer-open")).toBeVisible();
    // 抽屉里有菜单项
    await expect(page.locator(".ant-drawer")).toContainText("欢迎");
  });

  test("手机端：无横向溢出（scrollWidth <= clientWidth）", async ({ page }) => {
    await clearState(page);
    await uiLogin(page);
    await page.goto("devices");
    await page.waitForLoadState("networkidle");
    const overflow = await page.evaluate(() => {
      return document.documentElement.scrollWidth - document.documentElement.clientWidth;
    });
    expect(overflow).toBeLessThanOrEqual(1);
  });

  test("手机端：侧栏不常驻（点菜单后抽屉关闭）", async ({ page }) => {
    await clearState(page);
    await uiLogin(page);
    await page.locator(".anticon-menu-unfold").first().click();
    await page.locator(".ant-drawer").getByText("设备").first().click();
    await page.waitForTimeout(600);
    await expect(page.locator(".ant-drawer-open")).toHaveCount(0);
    await expect(page).toHaveURL(/\/devices/);
  });
});
