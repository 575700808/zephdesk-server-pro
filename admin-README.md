<p align="center">
  <img src="docs/zephdesk-logo.svg" width="96" alt="ZephDesk logo"/>
</p>

# ZephDesk Console

<p align="center">
  <a href="https://github.com/575700808/zephdesk-console/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue.svg"/></a>
  <a href="https://github.com/575700808/zephdesk"><img src="https://img.shields.io/badge/series-ZephDesk-6c5ce7.svg"/></a>
  <img src="https://img.shields.io/badge/React-Umi%20%2B%20antd-61dafb.svg"/>
  <img src="https://img.shields.io/badge/e2e-Playwright-2ea44f.svg"/>
</p>

**ZephDesk Console** 是 ZephDesk 自托管远程桌面平台的**管理控制台前端**。
本仓库自 [zephdesk-server-pro](https://github.com/575700808/zephdesk-server-pro)（原 monorepo）拆分而来，历史提交完整保留。

> 与 RustDesk 官方（Purslane Tech Pte. Ltd.）**无任何隶属、合作或背书关系**。

## 功能

- 登录（含 2FA）/ 用户管理 / 组织架构（部门/角色/权限）
- 设备管理（列表/分组/编辑绑定/权限）
- 地址簿（个人/共享，标签/收藏）
- 日志（登录日志含客户端来源、管理操作审计、连接审计）
- 自定义客户端构建（GitHub Actions 驱动，代理/PAT/SSH key 配置）
- 服务端升级、品牌配置（site_name/logo/favicon 下发）

## 技术栈

React 18 / UmiJS / Ant Design / Playwright（e2e）

## 构建

```bash
npm install
npx max build     # 产物 dist/
npm start         # 开发服务器
```

## 部署

构建产物 `dist/` 由 [zephdesk-api](https://github.com/575700808/zephdesk-api) 的静态服务托管（`/console/`）。

## 相关仓库

- [zephdesk](https://github.com/575700808/zephdesk) — 客户端
- [zephdesk-server](https://github.com/575700808/zephdesk-server) — ID/中继服务端（hbbs/hbbr）
- [zephdesk-api](https://github.com/575700808/zephdesk-api) — API 服务端（本前端的后端）

## 许可

[AGPL-3.0](LICENSE)
