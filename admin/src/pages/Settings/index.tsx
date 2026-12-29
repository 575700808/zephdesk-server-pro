import React, { useEffect, useState } from "react";
import { Card, Descriptions, Tag, Button, Space, Typography, message, Switch, Input, Select } from "antd";
import { api } from "@/services/api";
import { useI18n } from "@/i18n";

const { Title } = Typography;

export default function Settings() {
  const { t } = useI18n();
  const [server, setServer] = useState<any>({});
  const [app, setApp] = useState<any>({});
  const [loading, setLoading] = useState(false);
  const [acRules, setAcRules] = useState<any[]>([]);
  const [secContent, setSecContent] = useState<string>("{}");
  const [tfaEnabled, setTfaEnabled] = useState(false);
  const [tfaSecret, setTfaSecret] = useState("");
  const [tfaCode, setTfaCode] = useState("");
  const [tfaBackup, setTfaBackup] = useState<string[]>([]);
  const [smtp, setSmtp] = useState<any>({});
  const [smtpSaving, setSmtpSaving] = useState(false);
  const [oidc, setOidc] = useState<any>({});
  const [oidcSaving, setOidcSaving] = useState(false);
  const [ldap, setLdap] = useState<any>({});
  const [ldapSaving, setLdapSaving] = useState(false);
  const [secSaving, setSecSaving] = useState(false);

  const load = async () => {
    setLoading(true);
    try {
      const [s, a, rules] = await Promise.all([api.configServer(), api.configApp(), api.accessControlRules()]);
      setAcRules(rules || []);
      try { const sec = await api.securityCurrent(); setSecContent(sec?.content || "{}"); } catch {}
      try { const st = await api.twofaStatus(); setTfaEnabled(!!st?.enabled); } catch {}
      try { const sm = await api.smtpCurrent(); setSmtp(sm || {}); } catch {}
      try { const od = await api.oidcCurrent(); setOidc(od || {}); } catch {}
      try { const ld = await api.ldapCurrent(); setLdap(ld || {}); } catch {}
      setServer(s || {});
      setApp(a || {});
    } catch (e: any) { message.error(e.message); }
    finally { setLoading(false); }
  };

  const adminLoad = async () => {
    try { const rules = await api.accessControlRules(); setAcRules(rules || []); } catch {}
  };

  useEffect(() => { load(); }, []);

  return (
    <div>
      <Title level={4} style={{ margin: "0 0 16px" }}>{t("settings.title")}</Title>
      <Card size="small" title={t("settings.server")} style={{ marginBottom: 16 }} extra={<Button onClick={load} loading={loading}>{t("common.refresh")}</Button>}>
        <Descriptions column={1} size="small" bordered>
          <Descriptions.Item label={t("settings.idServer")}>{server.id_server || "-"}</Descriptions.Item>
          <Descriptions.Item label={t("settings.relayServer")}>{server.relay_server || "-"}</Descriptions.Item>
          <Descriptions.Item label={t("settings.apiServer")}>{server.api_server || "-"}</Descriptions.Item>
          <Descriptions.Item label={t("settings.key")}>{server.key || "-"}</Descriptions.Item>
        </Descriptions>
      </Card>
      <Card size="small" title={t("settings.app")}>
        <Descriptions column={1} size="small" bordered>
          <Descriptions.Item label={t("settings.webClient")}>
            <Tag color={app.web_client ? "success" : "default"}>{app.web_client ? t("settings.enabled") : t("common.disabled")}</Tag>
          </Descriptions.Item>
          <Descriptions.Item label={t("settings.register")}>
            <Tag color={app.register ? "success" : "default"}>{app.register ? t("settings.registerOpen") : t("settings.registerClosed")}</Tag>
          </Descriptions.Item>
        </Descriptions>
      </Card>
      <Card size="small" title={t("access.title")} style={{ marginTop: 16 }}>
        <Space direction="vertical" style={{ width: "100%" }}>
          <Space>
            <span>{t("access.allowUnassigned")}</span>
            <Switch
              checked={acRules.find((r: any) => r.rule_key === "allow_unassigned")?.rule_value === "true"}
              onChange={async (v) => {
                try {
                  await api.accessControlRuleSet({ rule_key: "allow_unassigned", rule_value: v ? "true" : "false" });
                  message.success(t("common.success"));
                  adminLoad();
                } catch (e: any) { message.error(e.message); }
              }}
            />
          </Space>
        </Space>
      </Card>

      <Card size="small" title={t("security.title")} style={{ marginTop: 16 }}>
        <Space direction="vertical" style={{ width: "100%" }}>
          <Typography.Text type="secondary">{t("security.hint")}</Typography.Text>
          <Input.TextArea
            rows={6}
            value={secContent}
            onChange={(e) => setSecContent(e.target.value)}
            placeholder='{"security.force-login":"Y","security.verification-method":"use-both-password"}'
          />
          <Button
            type="primary"
            loading={secSaving}
            onClick={async () => {
              setSecSaving(true);
              try {
                await api.securitySave(secContent);
                message.success(t("common.success"));
              } catch (e: any) { message.error(e.message); }
              finally { setSecSaving(false); }
            }}
          >{t("common.save")}</Button>
        </Space>
      </Card>

      <Card size="small" title={t("twofa.title")} style={{ marginTop: 16 }}>
        <Space direction="vertical" style={{ width: "100%" }}>
          <Tag color={tfaEnabled ? "success" : "default"}>
            {tfaEnabled ? t("twofa.enabled") : t("twofa.disabled")}
          </Tag>
          {!tfaEnabled && (
            <Space wrap>
              <Button onClick={async () => {
                try {
                  const d = await api.twofaSetup();
                  setTfaSecret(d.secret || "");
                  message.info(d.otpauth || "");
                } catch (e: any) { message.error(e.message); }
              }}>{t("twofa.setup")}</Button>
              {tfaSecret && (
                <>
                  <Input placeholder={t("twofa.codePlaceholder")} value={tfaCode}
                    onChange={(e) => setTfaCode(e.target.value)} style={{ width: 160 }} />
                  <Button type="primary" onClick={async () => {
                    try {
                      const d = await api.twofaEnable(tfaCode);
                      setTfaEnabled(true);
                      setTfaBackup(d.backup_codes || []);
                      message.success(t("twofa.enabledOk"));
                    } catch (e: any) { message.error(e.message); }
                  }}>{t("twofa.enable")}</Button>
                </>
              )}
            </Space>
          )}
          {tfaEnabled && (
            <Space wrap>
              <Input placeholder={t("twofa.codePlaceholder")} value={tfaCode}
                onChange={(e) => setTfaCode(e.target.value)} style={{ width: 160 }} />
              <Button danger onClick={async () => {
                try {
                  await api.twofaDisable(tfaCode);
                  setTfaEnabled(false);
                  message.success(t("twofa.disabledOk"));
                } catch (e: any) { message.error(e.message); }
              }}>{t("twofa.disable")}</Button>
            </Space>
          )}
          {tfaBackup.length > 0 && (
            <div>
              <Tag color="orange">{t("twofa.backupCodes")}</Tag>
              <code style={{ fontSize: 12 }}>{tfaBackup.join("  ")}</code>
            </div>
          )}
        </Space>
      </Card>

      <Card size="small" title={t("smtp.title")} style={{ marginTop: 16 }}>
        <Space direction="vertical" style={{ width: "100%" }}>
          <Input placeholder={t("smtp.host")} value={smtp.host || ""}
            onChange={(e) => setSmtp({ ...smtp, host: e.target.value })} style={{ width: 260 }} />
          <Input placeholder={t("smtp.port")} value={smtp.port || 587}
            onChange={(e) => setSmtp({ ...smtp, port: Number(e.target.value) })} style={{ width: 120 }} />
          <Input placeholder={t("smtp.username")} value={smtp.username || ""}
            onChange={(e) => setSmtp({ ...smtp, username: e.target.value })} style={{ width: 220 }} />
          <Input.Password placeholder={t("smtp.password")} value={smtp.password || ""}
            onChange={(e) => setSmtp({ ...smtp, password: e.target.value })} style={{ width: 220 }} />
          <Input placeholder={t("smtp.from")} value={smtp.from_addr || ""}
            onChange={(e) => setSmtp({ ...smtp, from_addr: e.target.value })} style={{ width: 260 }} />
          <Space>
            <span>{t("smtp.tls")}</span>
            <Switch checked={!!smtp.tls} onChange={(v) => setSmtp({ ...smtp, tls: v })} />
          </Space>
          <Space>
            <Button type="primary" loading={smtpSaving} onClick={async () => {
              setSmtpSaving(true);
              try {
                await api.smtpSave(smtp);
                message.success(t("common.success"));
                const sm = await api.smtpCurrent(); setSmtp(sm || {});
              } catch (e: any) { message.error(e.message); }
              finally { setSmtpSaving(false); }
            }}>{t("common.save")}</Button>
            <Button onClick={async () => {
              try {
                await api.smtpTest(smtp.from_addr || smtp.username || "");
                message.success(t("smtp.testOk"));
              } catch (e: any) { message.error(e.message); }
            }}>{t("smtp.test")}</Button>
          </Space>
        </Space>
      </Card>

      <Card size="small" title={t("oidc.title")} style={{ marginTop: 16 }}>
        <Space direction="vertical" style={{ width: "100%" }}>
          <Input placeholder={t("oidc.issuer")} value={oidc.issuer || ""}
            onChange={(e) => setOidc({ ...oidc, issuer: e.target.value })} style={{ width: 320 }} />
          <Input placeholder={t("oidc.clientId")} value={oidc.client_id || ""}
            onChange={(e) => setOidc({ ...oidc, client_id: e.target.value })} style={{ width: 260 }} />
          <Input.Password placeholder={t("oidc.clientSecret")} value={oidc.client_secret || ""}
            onChange={(e) => setOidc({ ...oidc, client_secret: e.target.value })} style={{ width: 260 }} />
          <Input placeholder={t("oidc.redirectUri")} value={oidc.redirect_uri || ""}
            onChange={(e) => setOidc({ ...oidc, redirect_uri: e.target.value })} style={{ width: 360 }} />
          <Space>
            <span>{t("oidc.enabled")}</span>
            <Switch checked={!!oidc.enabled} onChange={(v) => setOidc({ ...oidc, enabled: v })} />
          </Space>
          <Space>
            <span>{t("oidc.autoCreate")}</span>
            <Switch checked={oidc.auto_create !== false} onChange={(v) => setOidc({ ...oidc, auto_create: v })} />
          </Space>
          <Button type="primary" loading={oidcSaving} onClick={async () => {
            setOidcSaving(true);
            try {
              await api.oidcSave(oidc);
              message.success(t("common.success"));
              const od = await api.oidcCurrent(); setOidc(od || {});
            } catch (e: any) { message.error(e.message); }
            finally { setOidcSaving(false); }
          }}>{t("common.save")}</Button>
        </Space>
      </Card>

      <Card size="small" title={t("ldap.title")} style={{ marginTop: 16 }}>
        <Space direction="vertical" style={{ width: "100%" }}>
          <Input placeholder={t("ldap.host")} value={ldap.host || ""}
            onChange={(e) => setLdap({ ...ldap, host: e.target.value })} style={{ width: 260 }} />
          <Input placeholder={t("ldap.port")} value={ldap.port || 389}
            onChange={(e) => setLdap({ ...ldap, port: Number(e.target.value) })} style={{ width: 120 }} />
          <Input placeholder={t("ldap.baseDn")} value={ldap.base_dn || ""}
            onChange={(e) => setLdap({ ...ldap, base_dn: e.target.value })} style={{ width: 320 }} />
          <Input placeholder={t("ldap.bindDn")} value={ldap.bind_dn || ""}
            onChange={(e) => setLdap({ ...ldap, bind_dn: e.target.value })} style={{ width: 320 }} />
          <Input.Password placeholder={t("ldap.bindPassword")} value={ldap.bind_password || ""}
            onChange={(e) => setLdap({ ...ldap, bind_password: e.target.value })} style={{ width: 260 }} />
          <Input placeholder={t("ldap.userFilter")} value={ldap.user_filter || ""}
            onChange={(e) => setLdap({ ...ldap, user_filter: e.target.value })} style={{ width: 300 }} />
          <Space>
            <span>{t("ldap.enabled")}</span>
            <Switch checked={!!ldap.enabled} onChange={(v) => setLdap({ ...ldap, enabled: v })} />
          </Space>
          <Space>
            <span>{t("ldap.tls")}</span>
            <Switch checked={!!ldap.tls} onChange={(v) => setLdap({ ...ldap, tls: v })} />
          </Space>
          <Button type="primary" loading={ldapSaving} onClick={async () => {
            setLdapSaving(true);
            try {
              await api.ldapSave(ldap);
              message.success(t("common.success"));
              const ld = await api.ldapCurrent(); setLdap(ld || {});
            } catch (e: any) { message.error(e.message); }
            finally { setLdapSaving(false); }
          }}>{t("common.save")}</Button>
        </Space>
      </Card>

    </div>
  );
}
