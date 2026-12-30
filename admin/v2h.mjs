import { chromium } from "playwright";
const BASE = "http://10.1.1.132:21114";
const b = await chromium.launch();
const ctx = await b.newContext({ locale: "zh-CN", viewport: { width: 1280, height: 800 } });
const p = await ctx.newPage();
await p.goto(BASE + "/console/web/");
await p.waitForTimeout(15000);
await p.mouse.click(104, 189);
await p.waitForTimeout(2500);
const view = await p.evaluateHandle(() => document.querySelector("flutter-view") || document.querySelector("body"));
for (let y = 450; y <= 505; y += 10) {
  const row = [];
  for (let x = 590; x <= 670; x += 10) {
    await p.mouse.move(x, y);
    await p.waitForTimeout(120);
    const c = await p.evaluate(el => el.style.cursor || getComputedStyle(el).cursor, view);
    row.push(`${x},${y}:${c}`);
  }
  console.log(row.join("  "));
}
