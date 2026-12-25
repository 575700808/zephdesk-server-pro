import React, { useEffect, useState } from "react";
import { Card, Form, Input, Button, Typography, message, Descriptions, Tag, Space } from "antd";
import { UserOutlined, LockOutlined } from "@ant-design/icons";

const { Title } = Typography;

export default function UserAccount() {
  const [info, setInfo] = useState<any>(null);
  const [perms, setPerms] = useState<any>(null);
  const [pwdForm] = Form.useForm();
  const [saving, setSaving] = useState(false);

  const auth = () => ({ Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` });

  useEffect(() => {
    fetch("/api/user/current", { headers: auth() }).then(r => r.json()).then(res => {
      if (res.code === 0) setInfo(res.data);
    }).catch(() => {});
    fetch("/api/user/permissions", { headers: auth() }).then(r => r.json()).then(res => {
      if (res.code === 0) setPerms(res.data);
    }).catch(() => {});
  }, []);

  const onChangePwd = async (v: any) => {
    setSaving(true);
    try {
      const res = await fetch("/api/user/change_cur_pwd", {
        method: "POST",
        headers: { "Content-Type": "application/json", ...auth() },
        body: JSON.stringify({ old_password: v.old_password, new_password: v.new_password }),
      }).then(r => r.json());
      if (res.code === 0) {
        message.success("密码修改成功");
        pwdForm.resetFields();
      } else {
        message.error(res.message || "修改失败");
      }
    } catch (e: any) {
      message.error(e.message || "修改失败");
    } finally {
      setSaving(false);
    }
  };

  return (
    <div>
      <Title level={4}><UserOutlined /> 账号设置</Title>

      <Card title="我的资料" style={{ marginBottom: 16 }}>
        {info ? (
          <Descriptions column={1} size="small">
            <Descriptions.Item label="用户名">{info.username}</Descriptions.Item>
            <Descriptions.Item label="昵称">{info.nickname || "-"}</Descriptions.Item>
            <Descriptions.Item label="邮箱">{info.email || "-"}</Descriptions.Item>
            <Descriptions.Item label="角色">{info.role_id ? `角色 #${info.role_id}` : "默认"}</Descriptions.Item>
            <Descriptions.Item label="公司">{info.company_id ? `#${info.company_id}` : "-"}</Descriptions.Item>
            <Descriptions.Item label="部门">{info.department_id ? `#${info.department_id}` : "-"}</Descriptions.Item>
          </Descriptions>
        ) : <span>加载中…</span>}
      </Card>

      <Card title="修改密码" style={{ marginBottom: 16 }}>
        <Form form={pwdForm} layout="vertical" onFinish={onChangePwd} style={{ maxWidth: 400 }}>
          <Form.Item name="old_password" label="当前密码" rules={[{ required: true, message: "请输入当前密码" }]}>
            <Input.Password prefix={<LockOutlined />} />
          </Form.Item>
          <Form.Item name="new_password" label="新密码" rules={[{ required: true, message: "请输入新密码" }]}>
            <Input.Password prefix={<LockOutlined />} />
          </Form.Item>
          <Form.Item>
            <Button type="primary" htmlType="submit" loading={saving}>修改密码</Button>
          </Form.Item>
        </Form>
      </Card>

      <Card title="我的权限">
        {perms ? (
          <Space wrap>
            {Object.entries(perms.permissions || {}).filter(([, v]) => v).map(([k]) => (
              <Tag key={k} color="blue">{k}</Tag>
            ))}
            {perms.is_super && <Tag color="red">超级管理员</Tag>}
          </Space>
        ) : <span>加载中…</span>}
      </Card>
    </div>
  );
}
