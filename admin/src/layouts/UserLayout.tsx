import React, { useState } from "react";
import { Layout, Menu, Button, Space, Dropdown, Avatar, message, Grid, Drawer } from "antd";
import { DesktopOutlined, BookOutlined, UserOutlined, LogoutOutlined, MenuUnfoldOutlined, SunOutlined, MoonOutlined } from "@ant-design/icons";
import { Outlet, useLocation, useNavigate } from "@umijs/max";
import { api, clearToken, getToken } from "@/services/api";
import { useThemeMode } from "@/theme";
import { useI18n } from "@/i18n";

const { Header, Sider, Content } = Layout;

export default function UserLayout() {
  const { t } = useI18n();
  const [branding, setBranding] = React.useState<any>(null);
  React.useEffect(() => {
    fetch("/api/branding").then(r => r.json()).then(j => { if (j && j.code === 0 && j.data) setBranding(j.data); }).catch(() => {});
  }, []);
  const { mode, resolved, setMode } = useThemeMode();
  const dark = resolved === "dark";
  const navigate = useNavigate();
  // 登录守卫：未登录一律回登录页
  React.useEffect(() => {
    if (!localStorage.getItem("rd-token")) navigate("/login", { replace: true });
  }, []);
  const location = useLocation();
  const [drawerOpen, setDrawerOpen] = useState(false);
  const screens = Grid.useBreakpoint();
  const isMobile = !screens.md;

  const menuItems = [
    { key: "/user/devices", icon: <DesktopOutlined />, label: "我的设备" },
    { key: "/user/address-books", icon: <BookOutlined />, label: "我的地址簿" },
    { key: "/user/account", icon: <UserOutlined />, label: "账号设置" },
  ];

  const onLogout = async () => {
    try { await api.logout(); } catch {}
    clearToken();
    message.success("已退出登录");
    navigate("/login");
  };

  return (
    <Layout style={{ minHeight: "100vh", background: dark ? "#141414" : "#f5f7fa" }}>
      <Header style={{ background: dark ? "#1f1f1f" : "#fff", padding: "0 16px", display: "flex", alignItems: "center", height: 56, lineHeight: "56px", position: "sticky", top: 0, zIndex: 100 }}>
        {isMobile && <Button type="text" style={{ color: dark ? "#fff" : "#141414", marginRight: 4 }} icon={<MenuUnfoldOutlined />} onClick={() => setDrawerOpen(true)} />}
        <div style={{ display: "flex", alignItems: "center", gap: 10, color: dark ? "#fff" : "#141414", fontWeight: 700, fontSize: 15 }}>
          <img src={branding?.logo_data || "/console/zephdesk_logo_32.png"} alt={branding?.site_name || "ZephDesk"} style={{ width: 26, height: 26, borderRadius: 6, display: "block" }} />
          <span>{!isMobile && (branding?.site_name || "ZephDesk Console")}</span>
        </div>
        <div style={{ flex: 1 }} />
        <Space size={12}>
          <Button type="text" style={{ color: dark ? "#fff" : "#141414" }} icon={dark ? <SunOutlined /> : <MoonOutlined />} onClick={() => setMode(dark ? "light" : "dark")} />
          <Avatar size={28} icon={<UserOutlined />} />
          <Button type="text" style={{ color: dark ? "#fff" : "#141414" }} icon={<LogoutOutlined />} onClick={onLogout}>退出</Button>
        </Space>
      </Header>
      <Layout>
        {!isMobile && (
          <Sider width={200} theme={dark ? "dark" : "light"} style={{ background: dark ? "#1f1f1f" : "#fff" }}>
            <Menu mode="inline" theme={dark ? "dark" : "light"} selectedKeys={[location.pathname]} items={menuItems} onClick={({ key }) => navigate(key)} />
          </Sider>
        )}
        <Content style={{ padding: 16 }}>
          <Outlet />
        </Content>
      </Layout>
      <Drawer placement="left" open={drawerOpen} onClose={() => setDrawerOpen(false)} width={220} styles={{ body: { padding: 0 } }}>
        <Menu mode="inline" selectedKeys={[location.pathname]} items={menuItems} onClick={({ key }) => { navigate(key); setDrawerOpen(false); }} />
      </Drawer>
    </Layout>
  );
}
