import React, { useState } from "react";
import {
  Card, Button, Space, Form, Input, Checkbox, Radio, Switch, Breadcrumb, Typography, Tabs,
} from "antd";
import {
  WindowsOutlined, AppleOutlined, LinuxOutlined, AndroidOutlined, UploadOutlined,
} from "@ant-design/icons";

const { Title } = Typography;

const osList = [
  { key: "windows", label: "Windows", icon: <WindowsOutlined /> },
  { key: "macos", label: "MacOS", icon: <AppleOutlined /> },
  { key: "linux", label: "Linux", icon: <LinuxOutlined /> },
  { key: "android", label: "Android", icon: <AndroidOutlined /> },
];

export default function DeviceCreate() {
  const [os, setOs] = useState("windows");

  return (
    <div>
      <Breadcrumb items={[{ title: "Custom Clients" }, { title: "Create" }]} />
      <Title level={4} style={{ margin: "8px 0 16px" }}>Create</Title>

      <Card size="small" title="OS" style={{ marginBottom: 16 }}>
        <Space size={16} wrap>
          {osList.map((o) => (
            <Button
              key={o.key}
              size="large"
              icon={o.icon}
              type={os === o.key ? "primary" : "default"}
              onClick={() => setOs(o.key)}
              style={{ width: 200, height: 48 }}
            >
              {o.label}
            </Button>
          ))}
        </Space>
      </Card>

      <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 16 }}>
        <Card size="small" title="General">
          <Form layout="vertical">
            <Form.Item label="Name of the configuration" required>
              <Input placeholder="SmartSupport-Winows" />
            </Form.Item>
            <Form.Item label="Application name" required>
              <Input placeholder="SmartSupport" />
            </Form.Item>
            <Form.Item>
              <Checkbox>MSI installer</Checkbox>
            </Form.Item>
            <Form.Item label="Connection type" required>
              <Radio.Group defaultValue="bidirectional">
                <Radio value="bidirectional">Bidirectional</Radio>
                <Radio value="incoming">Incoming</Radio>
                <Radio value="outgoing">Outgoing</Radio>
              </Radio.Group>
            </Form.Item>
            <Form.Item label="Options">
              <Space direction="vertical">
                <Checkbox>Disable installation</Checkbox>
                <Checkbox>Disable settings</Checkbox>
                <Checkbox>Disable address book</Checkbox>
                <Checkbox>Disable TCP listen port</Checkbox>
                <Checkbox>Disable user account</Checkbox>
              </Space>
            </Form.Item>
            <Form.Item label="Note">
              <Input placeholder="Note" />
            </Form.Item>
          </Form>
        </Card>

        <Space direction="vertical" size={16} style={{ width: "100%" }}>
          <Card size="small" title="Custom server">
            <Form layout="vertical">
              <Form.Item label="Host"><Input placeholder="example.com" /></Form.Item>
              <Form.Item label="Key"><Input placeholder="50bwsde3unUcJBt..." /></Form.Item>
              <Form.Item label="API"><Input placeholder="https://example.com" /></Form.Item>
            </Form>
          </Card>
          <Card size="small" title="Visual">
            <Form layout="vertical">
              <Form.Item label="Application icon">
                <Button icon={<UploadOutlined />} block>Click or drag to upload</Button>
              </Form.Item>
              <Form.Item label="Logo">
                <Button icon={<UploadOutlined />} block>Click or drag to upload</Button>
              </Form.Item>
            </Form>
          </Card>
          <Card size="small" title="Security">
            <Space>
              <span>Preset password:</span>
              <Switch />
            </Space>
          </Card>
        </Space>
      </div>
    </div>
  );
}
