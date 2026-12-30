<p align="center">
  <img src="docs/zephdesk-logo.svg" width="96" alt="ZephDesk logo"/>
</p>

# ZephDesk API

<p align="center">
  <a href="https://github.com/575700808/zephdesk-api/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue.svg"/></a>
  <a href="https://github.com/575700808/zephdesk"><img src="https://img.shields.io/badge/series-ZephDesk-6c5ce7.svg"/></a>
  <img src="https://img.shields.io/badge/Rust-axum%20%2B%20sqlx-orange.svg"/>
  <img src="https://img.shields.io/badge/DB-PostgreSQL-blue.svg"/>
</p>

**ZephDesk API** 是 ZephDesk 自托管远程桌面平台的**服务端 API + Web 客户端静态服务**。
本仓库自 [zephdesk-server-pro](https://github.com/575700808/zephdesk-server-pro)（原 monorepo）拆分而来，历史提交完整保留。

> 与 RustDesk 官方（Purslane Tech Pte. Ltd.）**无任何隶属、合作或背书关系**；
> "RustDesk" 仅作来源描述（描述性引用），其商标归权利所有人所有。

## 功能

- **账号体系**：注册 / 登录（JWT）/ 2FA / OIDC / LDAP / 密码策略（argon2 哈希）
- **设备与用户管理**：设备列表、分组、用户绑定、权限（ACL）
- **地址簿**：个人/共享地址簿（`/api/ab/personal`、`/api/ab/peers` 分页）
- **审计与日志**：登录日志（客户端/控制台区分，含失败记录）、管理操作审计、连接审计
- **WebClient2**：内嵌 RustDesk WebClient V2 静态服务（`/console/web/`、`/webclient2/`），品牌注入 + 动态服务器配置下发
- **自定义客户端构建**：GitHub Actions 驱动的安装包生成（SSH key / PAT / 代理配置）
- **服务端升级**：API 分支自升级（zd-upgrade）
- **消息通知**：SMTP 邮件（AES 加密存储）、飞书告警桥接

## 技术栈

Rust / axum / sqlx / PostgreSQL / JWT (HS256)

## 构建

```bash
cargo build --release
# 产物：target/release/zephdesk-server-pro
```

## 运行

依赖 PostgreSQL。关键环境变量：

| 变量 | 说明 |
|---|---|
| `RUSTDESK_API_JWT_KEY` | JWT 签名密钥（与 hbbs `--must-login` 共享验签）|
| `DATABASE_URL` / PG 连接配置 | PostgreSQL 连接 |
| `RUSTDESK_API_RUSTDESK_ID_SERVER` | 下发给客户端的 ID 服务器 |
| `RUSTDESK_API_RELAY_SERVER` | 下发给客户端的中继服务器 |

## 相关仓库

- [zephdesk](https://github.com/575700808/zephdesk) — 客户端
- [zephdesk-server](https://github.com/575700808/zephdesk-server) — ID/中继服务端（hbbs/hbbr）
- [zephdesk-console](https://github.com/575700808/zephdesk-console) — 管理控制台前端

## 许可

[AGPL-3.0](LICENSE)（基于 RustDesk API 生态，AGPL-3.0）
