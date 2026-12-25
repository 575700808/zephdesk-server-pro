import React, { useState } from "react";
import { Layout, Menu, Avatar, Dropdown, Space, Button, Grid, Drawer } from "antd";
import {
  HomeOutlined,
  DesktopOutlined,
  FileSearchOutlined,
  TeamOutlined,
  ApartmentOutlined,
  BookOutlined,
  ThunderboltOutlined,
  AppstoreOutlined,
  SettingOutlined,
  SunOutlined,
  MoonOutlined,
  GlobalOutlined,
  UserOutlined,
  LogoutOutlined,
  MenuFoldOutlined,
  MenuUnfoldOutlined,
} from "@ant-design/icons";
import { Outlet, useLocation, useNavigate } from "@umijs/max";
import { message } from "antd";
import { api, clearToken, getToken } from "@/services/api";
import { useThemeMode } from "@/theme";
import { useI18n } from "@/i18n";
import { CheckOutlined } from "@ant-design/icons";
import { DownOutlined } from "@ant-design/icons";

const { Header, Sider, Content } = Layout;

export default function AdminLayout() {
  const { mode: themeMode, resolved, setMode: setThemeMode } = useThemeMode();
  const { locale, setLocale, t } = useI18n();
  const navigate = useNavigate();
  const location = useLocation();
  const [collapsed, setCollapsed] = useState(false);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const screens = Grid.useBreakpoint();
  const isMobile = !screens.md; // < 768px 视为移动端

  const menuItems = [
    { key: "/welcome", icon: <HomeOutlined />, label: t("menu.welcome") },
    { key: "/devices", icon: <DesktopOutlined />, label: t("menu.devices") },
    {
      key: "logs",
      icon: <FileSearchOutlined />,
      label: t("menu.logs"),
      children: [
        { key: "/logs/connection", label: t("menu.logs.connection") },
        { key: "/logs/file", label: t("menu.logs.file") },
        { key: "/logs/alarm", label: t("menu.logs.alarm") },
        { key: "/logs/console", label: t("menu.logs.console") },
      ],
    },
    { key: "/users", icon: <TeamOutlined />, label: t("menu.users") },
    { key: "/roles", icon: <TeamOutlined />, label: "角色管理" },
    { key: "/org", icon: <ApartmentOutlined />, label: "组织架构" },
    { key: "/groups", icon: <ApartmentOutlined />, label: t("menu.groups") },
    { key: "/address-books", icon: <BookOutlined />, label: t("menu.addressBooks") },
    { key: "/strategies", icon: <ThunderboltOutlined />, label: t("menu.strategies") },
    { key: "/custom-clients", icon: <AppstoreOutlined />, label: t("menu.customClients") },
    {
      key: "settings",
      icon: <SettingOutlined />,
      label: t("menu.settings"),
      children: [
        { key: "/settings/server", label: t("menu.settings.server") },
        { key: "/settings/relay", label: t("menu.settings.relay") },
        { key: "/settings/blacklist", label: t("menu.settings.blacklist") },
        { key: "/settings/api-token", label: t("menu.settings.apiToken") },
      ],
    },
  ];

  const selectedKey = location.pathname === "/" ? "/welcome" : location.pathname;
  const dark = resolved === "dark";

  // 官方深色：侧栏/顶栏近黑，选中项深灰高亮
  const DARK_BG = "#0d0f12";
  const DARK_HOVER = "#1a1c20";
  const DARK_SELECTED = "#1f1f1f";
  const DARK_TEXT = "rgba(255,255,255,0.85)";
  const DARK_TEXT_DIM = "rgba(255,255,255,0.55)";

  return (
    <Layout style={{ minHeight: "100vh", background: dark ? "#141414" : "#f5f7fa" }}>
      <Header
        style={{
          background: dark ? DARK_BG : "#ffffff",
          padding: "0 16px",
          display: "flex",
          alignItems: "center",
          height: 56,
          lineHeight: "56px",
          position: "sticky",
          top: 0,
          zIndex: 100,
          borderBottom: dark ? "none" : "1px solid #f0f0f0",
        }}
      >
        {isMobile && (
          <Button
            type="text"
            style={{ color: dark ? "#fff" : "#141414", marginRight: 4 }}
            icon={<MenuUnfoldOutlined />}
            onClick={() => setDrawerOpen(true)}
          />
        )}
        <div style={{ display: "flex", alignItems: "center", gap: 10, color: dark ? "#fff" : "#141414", fontWeight: 700, fontSize: 15 }}>
          <div style={{
            width: 26, height: 26, borderRadius: 6, background: "#1677ff",
            display: "flex", alignItems: "center", justifyContent: "center", fontSize: 12,
          }}>RD</div>
          <span>{!isMobile && "ZephDesk Console"}</span>
        </div>
        <div style={{ flex: 1 }} />
        <Space size={16}>
          {/* 主题：深色 → 浅色 → 跟随系统 循环 */}
          <Dropdown
            trigger={["click"]}
            menu={{
              selectable: true,
              selectedKeys: [themeMode],
              items: [
                { key: "dark", label: t("common.themeDark"), icon: themeMode === "dark" ? <CheckOutlined /> : <MoonOutlined /> },
                { key: "light", label: t("common.themeLight"), icon: themeMode === "light" ? <CheckOutlined /> : <SunOutlined /> },
                { key: "system", label: t("common.themeSystem"), icon: themeMode === "system" ? <CheckOutlined /> : <DesktopOutlined /> },
              ],
              onClick: ({ key }) => setThemeMode(key as any),
            }}
          >
            <Button
              type="text"
              style={{ color: dark ? "#fff" : "#141414" }}
              icon={themeMode === "system" ? <DesktopOutlined /> : (dark ? <SunOutlined /> : <MoonOutlined />)}
            />
          </Dropdown>
          {/* 语言：中文 ⇄ English */}
          <Dropdown
            trigger={["click"]}
            menu={{
              selectable: true,
              selectedKeys: [locale],
              items: [
                { key: "zh-CN", label: "简体中文" },
                { key: "en-US", label: "English" },
              ],
              onClick: ({ key }) => setLocale(key as any),
            }}
          >
            <Button type="text" style={{ color: dark ? "#fff" : "#141414" }} icon={<GlobalOutlined />} />
          </Dropdown>
          <Dropdown
            menu={{
              items: [
                { key: "admin", icon: <UserOutlined />, label: "admin" },
                { type: "divider" },
                { key: "logout", icon: <LogoutOutlined />, label: t("common.logout") },
              ],
              onClick: async ({ key }) => {
                if (key === "logout") {
                  try { await api.logout(); } catch {}
                  clearToken();
                  message.success(t("login.loggedOut"));
                  navigate("/login");
                }
              },
            }}
          >
            <Space style={{ cursor: "pointer", color: dark ? "#fff" : "#141414" }}>
              <Avatar size="small" style={{ background: "#1677ff" }} icon={<UserOutlined />} />
              <span>admin</span>
            </Space>
          </Dropdown>
        </Space>
      </Header>

      <Layout>
        {!isMobile && (
        <Sider
          theme="light"
          width={220}
          collapsible
          collapsed={collapsed}
          onCollapse={setCollapsed}
          trigger={null}
          style={{
            background: dark ? DARK_BG : "#ffffff",
            borderRight: `1px solid ${dark ? "#1f1f1f" : "#f0f0f0"}`,
            position: "sticky",
            top: 56,
            height: "calc(100vh - 56px)",
            overflow: "auto",
          }}
        >
          <Menu
            theme={dark ? "dark" : "light"}
            mode="inline"
            selectedKeys={[selectedKey]}
            defaultOpenKeys={["logs", "settings"]}
            items={menuItems as any}
            onClick={({ key }) => navigate(key)}
            style={{
              borderInlineEnd: "none",
              background: "transparent",
              ...(dark
                ? {
                    "--ant-menu-dark-item-bg": "transparent",
                  }
                : {}),
            }}
            className={dark ? "pro-dark-menu" : undefined}
          />
          <div
            onClick={() => setCollapsed(!collapsed)}
            style={{
              position: "sticky",
              bottom: 0,
              padding: "8px 16px",
              cursor: "pointer",
              color: dark ? DARK_TEXT_DIM : "#555",
              borderTop: `1px solid ${dark ? "#1f1f1f" : "#f0f0f0"}`,
              background: dark ? DARK_BG : "#fff",
            }}
          >
            {collapsed ? <MenuUnfoldOutlined /> : <MenuFoldOutlined />}
          </div>
        </Sider>
        )}

        {isMobile && (
          <Drawer
            placement="left"
            width={240}
            open={drawerOpen}
            onClose={() => setDrawerOpen(false)}
            closable={false}
            bodyStyle={{ padding: 0, background: dark ? DARK_BG : "#ffffff" }}
            headerStyle={{ display: "none" }}
          >
            <Menu
              theme={dark ? "dark" : "light"}
              mode="inline"
              selectedKeys={[selectedKey]}
              defaultOpenKeys={["logs", "settings"]}
              items={menuItems as any}
              onClick={({ key }) => { navigate(key); setDrawerOpen(false); }}
              style={{ borderInlineEnd: "none", background: "transparent" }}
              className={dark ? "pro-dark-menu" : undefined}
            />
          </Drawer>
        )}

        <Content style={{ padding: isMobile ? 12 : 20 }}>
          <Outlet />
        </Content>
      </Layout>

      {/* 深色菜单样式微调，贴官方：选中项深灰底、无蓝底 */}
      <style>{`
        body { margin: 0; }
        @media (max-width: 767px) {
          .ant-table { font-size: 12px; }
          .ant-table-thead > tr > th { white-space: nowrap; }
          .ant-table-tbody > tr > td { white-space: nowrap; }
          .ant-card-body { padding: 12px !important; }
          .ant-card-head { padding: 0 12px !important; }
          .ant-table-wrapper .ant-table { overflow-x: auto; }
          .ant-table-wrapper .ant-table table { min-width: 600px; }
          .ant-space { flex-wrap: wrap; }
        }
        .pro-dark-menu.ant-menu-dark {
          background: ${DARK_BG} !important;
        }
        .pro-dark-menu.ant-menu-dark .ant-menu-item,
        .pro-dark-menu.ant-menu-dark .ant-menu-submenu-title {
          color: ${DARK_TEXT};
        }
        .pro-dark-menu.ant-menu-dark .ant-menu-item:hover,
        .pro-dark-menu.ant-menu-dark .ant-menu-submenu-title:hover {
          background: ${DARK_HOVER} !important;
        }
        .pro-dark-menu.ant-menu-dark .ant-menu-item-selected {
          background: ${DARK_SELECTED} !important;
          color: #fff !important;
        }
        .pro-dark-menu.ant-menu-dark .ant-menu-sub {
          background: ${DARK_BG} !important;
        }
      `}</style>
    </Layout>
  );
}
