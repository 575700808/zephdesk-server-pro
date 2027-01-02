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
- 设备管理、分组、地址簿（标签/颜色/备注全链路客户端双向同步）、策略、安全设置、审计日志、API Token
- Web 控制台（`/console/web/`，内嵌 RustDesk WebClient）
- 普通用户面板（用户中心：我的设备/地址簿/账号设置，中英双语，统一登录入口 + 控制台入口）

## 安全加固（2027-01）

- 登录限速：console + 客户端双入口，5 分钟 10 次失败锁定（429）
- CORS 白名单（`CORS_ORIGINS`）与管理面 IP 白名单（`ADMIN_IP_WHITELIST`，支持 CIDR；公网直连不信 XFF）
- 审计三表（连接/文件/控制台）append-only 触发器防篡改；删除端点下线
- 审计保留：`AUDIT_RETENTION_DAYS`（默认 180）定时清理，replica 特权路径是唯一合法删除通道
- 地址簿密码 AES-256-GCM 加密落库（`RD_BUILD_KEY` 主密钥）
- 2FA 强制开关（`REQUIRE_2FA`）+ 配置下发默认关闭（`CONFIG_PUSH_ENABLED`）
- OIDC 用户：回调按身份分流（管理员→控制台/普通用户→用户面板），密码由 IdP 管理不可本地修改

## 审计增强（2027-01）

- 连接审计：主控用户三层解析（设备归属 → 最近登录 → 授权），p2p 合成会话号，时长统计（客户端 close 补报）
- 文件审计：客户端上报全字段落库（uuid/conn_id/方向/路径），主控侧两端路径补报（action=ctrl），console 详情抽屉中文化
- 告警处置：独立处置记录表（谁/何时/动作/备注），处置历史时间线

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
