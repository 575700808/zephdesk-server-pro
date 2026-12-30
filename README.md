<p align="center">
  <img src="docs/zephdesk-logo.svg" width="96" alt="ZephDesk logo"/>
</p>

> **仓库结构**：本仓库是 ZephDesk Server Pro 的**开发主仓**（monorepo：`api/` + `admin/`）。
> 发布视图随主仓同步：API 服务端 → [zephdesk-api](https://github.com/575700808/zephdesk-api)，
> 管理控制台前端 → [zephdesk-console](https://github.com/575700808/zephdesk-console)。

# ZephDesk Server Pro

<p align="center">
  <a href="https://github.com/575700808/zephdesk-server-pro/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue.svg"/></a>
  <a href="https://github.com/575700808/zephdesk"><img src="https://img.shields.io/badge/series-ZephDesk-6c5ce7.svg"/></a>
  <img src="https://img.shields.io/badge/platform-web-rust-orange.svg"/>
</p>

**ZephDesk Server Pro** = 自研的远程桌面管理后端 + Web 控制台。

- `api/` — 后端 API 服务（Rust / axum / sqlx + PostgreSQL）
- `admin/` — 管理前端 + 用户面板（React / Umi / antd）

## 功能

- 账号体系（登录/JWT、2FA、SMTP、OIDC、LDAP）
- 权限模型（角色 + 权限位，参考 Snipe-IT）：超级管理员 / 管理员 / 普通用户，可自定义角色
- 组织架构：公司（分公司）→ 部门 → 位置
- 设备管理、分组、地址簿、策略、安全设置、审计日志、API Token
- Web 控制台（`/console/web/`，内嵌 RustDesk WebClient）
- 普通用户面板（`/console/admin/user/*`：我的设备/地址簿/账号）

## 路由

| 路径 | 内容 |
|---|---|
| `/` | 302 → `/console/login` |
| `/console/login` | 登录页 |
| `/console/admin/*` | 管理后台 |
| `/console/web/*` | WebClient |
| `/api/*` | API 接口 |

## 构建

### 后端
```bash
cd api && cargo build --release
```

### 前端
```bash
cd admin && npm install && npx max build
```

## 与上游的关系

本项目的原有功能基于 RustDesk 的 API 生态（AGPL-3.0）。ZephDesk Server Pro 的
权限体系、组织架构、Web 控制台、用户面板等为自研实现。

本软件与 RustDesk 官方（Purslane Tech Pte. Ltd.）**没有任何隶属、合作或背书关系**；
文中出现的 "RustDesk" 仅作来源描述（描述性引用），其商标归权利所有人所有。
内嵌的 WebClient 来自 RustDesk 开源项目（AGPL-3.0）。

## 许可

AGPL-3.0（见 LICENSE）
