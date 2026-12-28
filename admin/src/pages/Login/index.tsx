import React, { useEffect, useState } from "react";
import { Button, Card, Checkbox, Form, Input, message, Typography, Dropdown, Space } from "antd";
import { LockOutlined, UserOutlined, GlobalOutlined, SunOutlined, MoonOutlined, DesktopOutlined, CheckOutlined } from "@ant-design/icons";
import { useNavigate } from "@umijs/max";
import { api, setToken } from "@/services/api";
import { useThemeMode } from "@/theme";
import { useI18n } from "@/i18n";

const { Title, Text } = Typography;

export default function Login() {
  const { mode, resolved, setMode } = useThemeMode();
  const dark = resolved === "dark";
  const { locale, setLocale, t } = useI18n();
  const [loading, setLoading] = useState(false);
  const [oidcUrl, setOidcUrl] = useState<string>("");
  const [need2fa, setNeed2fa] = useState(false);
  const [otp, setOtp] = useState("");
  const [branding, setBranding] = useState<any>(null);
  const [form] = Form.useForm();
  const navigate = useNavigate();

  useEffect(() => {
    // 读品牌配置（site_name / logo / subtitle）
    fetch("/api/branding").then(r => r.json()).then(j => {
      if (j && j.code === 0 && j.data) setBranding(j.data);
    }).catch(() => {});
  }, []);

  useEffect(() => {
    // OIDC 回调：/?oidc_token=xxx → 存 token 并进 welcome
    const q = new URLSearchParams(window.location.search);
    const ot = q.get("oidc_token");
    if (ot) {
      setToken(ot);
      window.history.replaceState({}, "", window.location.pathname);
      navigate("/admin/welcome");
      return;
    }
    // 查询是否有可用的第三方登录
    api.loginOptions().then((opts: any) => {
      const o = (opts || []).find((x: any) => x.type === "oidc");
      if (o?.login_url) setOidcUrl(o.login_url);
    }).catch(() => {});
  }, []);

  const onFinish = async (values: any) => {
    setLoading(true);
    try {
      const data = await api.login(values.username, values.password, need2fa ? otp : undefined);
      setToken(data.access_token);
      try { localStorage.setItem("rd-user", JSON.stringify(data.user || {})); } catch {}
      message.success(t("login.success"));
      // 按角色分流：管理员 → /welcome（管理后台），普通用户 → /user/devices（用户面板）
      const isAdmin = data.user?.is_admin === true;
      navigate(isAdmin ? "/admin/welcome" : "/user/devices");
    } catch (e: any) {
      const msg = e?.message || "";
      if (msg.includes("Need2FA")) {
        setNeed2fa(true);
        message.info(t("login.need2fa"));
      } else {
        message.error(msg || t("login.failed"));
      }
    } finally {
      setLoading(false);
    }
  };

  return (
    <div
      style={{
        minHeight: "100vh",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        background: dark
          ? "linear-gradient(135deg, #1f1f1f 0%, #191919 100%)"
          : "linear-gradient(135deg, #f0f5ff 0%, #e6f4ff 100%)",
      }}
    >
      {/* 右上角：主题 + 语言 */}
      <div style={{ position: "fixed", top: 16, right: 16, display: "flex", gap: 8 }}>
        <Space size={8}>
          <Dropdown
            trigger={["click"]}
            menu={{
              selectable: true,
              selectedKeys: [mode],
              items: [
                { key: "dark", label: t("common.themeDark"), icon: mode === "dark" ? <CheckOutlined /> : <MoonOutlined /> },
                { key: "light", label: t("common.themeLight"), icon: mode === "light" ? <CheckOutlined /> : <SunOutlined /> },
                { key: "system", label: t("common.themeSystem"), icon: mode === "system" ? <CheckOutlined /> : <DesktopOutlined /> },
              ],
              onClick: ({ key }) => setMode(key as any),
            }}
          >
            <Button icon={mode === "system" ? <DesktopOutlined /> : (dark ? <SunOutlined /> : <MoonOutlined />)} />
          </Dropdown>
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
            <Button icon={<GlobalOutlined />}>{locale === "zh-CN" ? "中文" : "EN"}</Button>
          </Dropdown>
        </Space>
      </div>

      <Card style={{ width: "100%", maxWidth: 400, margin: "0 16px", borderRadius: 12, boxShadow: "0 8px 32px rgba(0,0,0,.12)" }}>
        <div style={{ textAlign: "center", marginBottom: 24 }}>
          <img src={branding?.logo_data || "/console/zephdesk_logo_48.png"} alt={branding?.site_name || "ZephDesk"} style={{ width: 48, height: 48, borderRadius: 12, display: "inline-block", objectFit: "contain" }} />
          <Title level={4} style={{ marginTop: 12, marginBottom: 4 }}>{branding?.site_name || t("login.title")}</Title>
          {(branding?.show_subtitle !== false) && (
            <Text type="secondary">{branding?.login_subtitle || t("login.subtitle")}</Text>
          )}
        </div>
        <Form form={form} onFinish={onFinish} size="large">
          <Form.Item name="username" rules={[{ required: true, message: t("login.usernameRequired") }]}>
            <Input prefix={<UserOutlined />} placeholder={t("login.username")} autoComplete="username" />
          </Form.Item>
          <Form.Item name="password" rules={[{ required: true, message: t("login.passwordRequired") }]}>
            <Input.Password prefix={<LockOutlined />} placeholder={t("login.password")} autoComplete="current-password" />
          </Form.Item>
          <Form.Item>
            <div style={{ display: "flex", justifyContent: "space-between" }}>
              <Form.Item name="remember" valuePropName="checked" noStyle><Checkbox>{t("login.remember")}</Checkbox></Form.Item>
              <a>{t("login.forgot")}</a>
            </div>
          </Form.Item>
          {need2fa && (
            <Form.Item>
              <Input placeholder={t("login.otpPlaceholder")} value={otp}
                onChange={(e) => setOtp(e.target.value)} autoComplete="one-time-code" />
            </Form.Item>
          )}
          <Form.Item><Button type="primary" htmlType="submit" block loading={loading}>{t("login.submit")}</Button></Form.Item>
        </Form>
        {oidcUrl && (
          <Button block onClick={() => { window.location.href = oidcUrl; }} style={{ marginTop: 8 }}>
            {t("login.oidc")}
          </Button>
        )}
      </Card>
      <div style={{
        position: "fixed", bottom: 16, left: 0, right: 0,
        textAlign: "center", fontSize: 12, color: dark ? "rgba(255,255,255,.45)" : "#8c8c8c",
        pointerEvents: "none",
      }}>
        © 2026 ZephDesk
      </div>
    </div>
  );
}
