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
  CloudUploadOutlined,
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
  const [branding, setBranding] = React.useState<any>(null);
  React.useEffect(() => {
    fetch("/api/branding").then(r => r.json()).then(j => { if (j && j.code === 0 && j.data) setBranding(j.data); }).catch(() => {});
  }, []);
  const navigate = useNavigate();
  const location = useLocation();
  // 登录守卫：未登录一律回登录页
  React.useEffect(() => {
    if (!localStorage.getItem("rd-token")) navigate("/login", { replace: true });
  }, []);
  const [collapsed, setCollapsed] = useState(false);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const screens = Grid.useBreakpoint();
  const isMobile = !screens.md; // < 768px 视为移动端

  const menuItems = [
    { key: "/admin/welcome", icon: <HomeOutlined />, label: t("menu.welcome") },
    { key: "/admin/devices", icon: <DesktopOutlined />, label: t("menu.devices") },
    {
      key: "logs",
      icon: <FileSearchOutlined />,
      label: t("menu.logs"),
      children: [
        { key: "/admin/logs/connection", label: t("menu.logs.connection") },
        { key: "/admin/logs/file", label: t("menu.logs.file") },
        { key: "/admin/logs/alarm", label: t("menu.logs.alarm") },
        { key: "/admin/logs/console", label: t("menu.logs.console") },
        { key: "/admin/logs/login", label: t("menu.logs.login") },
      ],
    },
    { key: "/admin/users", icon: <TeamOutlined />, label: t("menu.users") },
    { key: "/admin/roles", icon: <TeamOutlined />, label: "角色管理" },
    { key: "/admin/branding", icon: <SettingOutlined />, label: "品牌设置" },
    { key: "/admin/org", icon: <ApartmentOutlined />, label: "组织架构" },
    { key: "/admin/groups", icon: <ApartmentOutlined />, label: t("menu.groups") },
    { key: "/admin/address-books", icon: <BookOutlined />, label: t("menu.addressBooks") },
    { key: "/admin/strategies", icon: <ThunderboltOutlined />, label: t("menu.strategies") },
    { key: "/admin/custom-clients", icon: <AppstoreOutlined />, label: t("menu.customClients") },
    { key: "/admin/server-upgrade", icon: <CloudUploadOutlined />, label: t("menu.serverUpgrade") },
    { key: "webclient", icon: <DesktopOutlined />, label: "Web 远程桌面" },
    {
      key: "settings",
      icon: <SettingOutlined />,
      label: t("menu.settings"),
      children: [
        { key: "/admin/settings/server", label: t("menu.settings.server") },
        { key: "/admin/settings/api-token", label: t("menu.settings.apiToken") },
      ],
    },
  ];

  const selectedKey = location.pathname === "/" ? "/admin/welcome" : location.pathname;
  const dark = resolved === "dark";

  // 官方深色：侧栏/顶栏近黑，选中项深灰高亮
  const DARK_BG = "#0f1720";
  const DARK_HOVER = "#1c2a3a";
  const DARK_SELECTED = "#1677ff";
  const DARK_TEXT = "rgba(255,255,255,0.85)";
  const DARK_TEXT_DIM = "rgba(255,255,255,0.55)";

  return (
    <Layout style={{ minHeight: "100vh", background: dark ? "#121a22" : "#f5f7fa" }}>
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
          <img src={branding?.logo_data || "/console/zephdesk_logo_32.png"} alt={branding?.site_name || "ZephDesk"} style={{ width: 26, height: 26, borderRadius: 6, display: "block" }} />
          <span>{!isMobile && (branding?.site_name || "ZephDesk Console")}</span>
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
            onClick={({ key }) => { if (key === "webclient") { window.open("/console/web/", "_blank"); } else { navigate(key); } }}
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
              onClick={({ key }) => { if (key === "webclient") { window.open("/console/web/", "_blank"); } else { navigate(key); } setDrawerOpen(false); }}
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
        /* 深色模式滚动条：别用浏览器默认的白底 */
        .zd-dark-scroll, .zd-dark-scroll * {
          scrollbar-width: thin;
          scrollbar-color: #2a3a4a transparent;
        }
        .zd-dark-scroll ::-webkit-scrollbar,
        .zd-dark-scroll::-webkit-scrollbar {
          width: 8px;
          height: 8px;
        }
        .zd-dark-scroll ::-webkit-scrollbar-track,
        .zd-dark-scroll::-webkit-scrollbar-track { background: transparent; }
        .zd-dark-scroll ::-webkit-scrollbar-thumb,
        .zd-dark-scroll::-webkit-scrollbar-thumb {
          background: #2a3a4a;
          border-radius: 4px;
        }
        .zd-dark-scroll ::-webkit-scrollbar-thumb:hover,
        .zd-dark-scroll::-webkit-scrollbar-thumb:hover { background: #3a4d61; }
        html.zd-dark ::-webkit-scrollbar { width: 8px; height: 8px; }
        html.zd-dark ::-webkit-scrollbar-track { background: transparent; }
        html.zd-dark ::-webkit-scrollbar-thumb { background: #2a3a4a; border-radius: 4px; }
        html.zd-dark ::-webkit-scrollbar-corner { background: transparent; }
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
