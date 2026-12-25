import React from "react";
import { Card, Statistic, Row, Col, Tag, Table, Space, Button, Typography } from "antd";
import { DesktopOutlined, TeamOutlined, LinkOutlined, ArrowUpOutlined } from "@ant-design/icons";
import { useI18n } from "@/i18n";

const { Title } = Typography;

const data = [
  { key: "1", id: "arm64linux", hostname: "hzhou@hzhou-qemu", alias: "HappyValley", tags: ["Android"] },
  { key: "2", id: "20438935", hostname: "hzhou@hzhoudemac-mini", alias: "Build Server", tags: ["AMK", "Mac"] },
  { key: "3", id: "1700310865", hostname: "sansumg2", alias: "Monday", tags: ["Android", "Changji"] },
];

export default function Welcome() {
  const { t } = useI18n();

  const columns = [
    { title: t("common.id"), dataIndex: "id" },
    { title: t("devices.device"), dataIndex: "hostname" },
    { title: t("devices.alias"), dataIndex: "alias" },
    { title: "Tags", dataIndex: "tags", render: (tags: string[]) => <Space>{tags.map(x => <Tag key={x}>{x}</Tag>)}</Space> },
  ];

  return (
    <div>
      <Title level={4} style={{ margin: "0 0 16px" }}>{t("welcome.title")}</Title>
      <Row gutter={16} style={{ marginBottom: 16 }}>
        <Col span={6}><Card size="small"><Statistic title={t("welcome.devices")} value={128} prefix={<DesktopOutlined />} /></Card></Col>
        <Col span={6}><Card size="small"><Statistic title={t("welcome.online")} value={37} prefix={<LinkOutlined />} suffix={<Tag color="green">UP</Tag>} /></Card></Col>
        <Col span={6}><Card size="small"><Statistic title={t("welcome.users")} value={9} prefix={<TeamOutlined />} /></Card></Col>
        <Col span={6}><Card size="small"><Statistic title={t("welcome.connections")} value={214} prefix={<ArrowUpOutlined />} suffix={<Tag color="green">18%</Tag>} /></Card></Col>
      </Row>
      <Card size="small" title={t("welcome.recentDevices")} extra={<Button size="small" type="primary">{t("welcome.viewAll")}</Button>}>
        <Table columns={columns} dataSource={data} pagination={false} size="small" />
      </Card>
    </div>
  );
}
