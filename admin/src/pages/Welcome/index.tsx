import React, { useEffect, useState } from "react";
import { Card, Statistic, Row, Col, Tag, Table, Button, Typography, Spin } from "antd";
import { DesktopOutlined, TeamOutlined, LinkOutlined, ArrowUpOutlined } from "@ant-design/icons";
import { useNavigate } from "@umijs/max";
import { api } from "@/services/api";
import { useI18n } from "@/i18n";

const { Title } = Typography;

export default function Welcome() {
  const { t } = useI18n();
  const navigate = useNavigate();
  const [stats, setStats] = useState<any>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api.welcomeStats()
      .then((res: any) => setStats(res))
      .catch(() => {})
      .finally(() => setLoading(false));
  }, []);

  const columns = [
    { title: t("common.id"), dataIndex: "id" },
    { title: t("devices.device"), dataIndex: "hostname", render: (v: string) => v || "-" },
    { title: t("devices.alias"), dataIndex: "alias", render: (v: string) => v || "-" },
    { title: "OS", dataIndex: "os", render: (v: string) => v || "-" },
    {
      title: t("common.status"), dataIndex: "online",
      render: (v: boolean) => <Tag color={v ? "success" : "default"}>{v ? t("common.online") : t("common.offline")}</Tag>,
    },
  ];

  return (
    <div>
      <Title level={4} style={{ margin: "0 0 16px" }}>{t("welcome.title")}</Title>
      {loading ? (
        <div style={{ padding: 60, textAlign: "center" }}><Spin /></div>
      ) : (
        <>
          <Row gutter={16} style={{ marginBottom: 16 }}>
            <Col span={6}><Card size="small"><Statistic title={t("welcome.devices")} value={stats?.devices_total ?? 0} prefix={<DesktopOutlined />} /></Card></Col>
            <Col span={6}><Card size="small"><Statistic title={t("welcome.online")} value={stats?.devices_online ?? 0} prefix={<LinkOutlined />} suffix={<Tag color="green">UP</Tag>} /></Card></Col>
            <Col span={6}><Card size="small"><Statistic title={t("welcome.users")} value={stats?.users_total ?? 0} prefix={<TeamOutlined />} /></Card></Col>
            <Col span={6}><Card size="small"><Statistic title={t("welcome.connections")} value={stats?.week_conns ?? 0} prefix={<ArrowUpOutlined />} /></Card></Col>
          </Row>
          <Card size="small" title={t("welcome.recentDevices")} extra={<Button size="small" type="primary" onClick={() => navigate("/admin/devices")}>{t("welcome.viewAll")}</Button>}>
            <Table columns={columns} dataSource={stats?.recent || []} rowKey="id" pagination={false} size="small" loading={loading} />
          </Card>
        </>
      )}
    </div>
  );
}
