import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./e2e",
  timeout: 30_000,
  expect: { timeout: 8_000 },
  fullyParallel: false,
  workers: 1,
  retries: 0,
  reporter: [["list"]],
  use: {
    baseURL: (process.env.BASE_URL || "http://127.0.0.1:5301") + "/admin/",
    locale: "zh-CN",
    viewport: { width: 1280, height: 800 },
    screenshot: "only-on-failure",
    trace: "retain-on-failure",
  },
  // 测试用的账号
  // 见 e2e/helpers.ts 里的 ADMIN
});
