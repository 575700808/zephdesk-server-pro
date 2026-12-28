import React, { useEffect, useState } from "react";
import { Card, Form, Input, Button, message, Upload, Space, Switch, Typography, ColorPicker } from "antd";
import { UploadOutlined } from "@ant-design/icons";

const { Title, Text } = Typography;

interface Branding {
  site_name: string;
  logo_data: string;
  favicon_data: string;
  primary_color: string;
  login_subtitle: string;
  show_subtitle: boolean;
  footer_text: string;
}

const authHeaders = () => ({ Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` });

export default function BrandingSettings() {
  const [form] = Form.useForm();
  const [loading, setLoading] = useState(false);
  const [logo, setLogo] = useState<string>("");
  const [favicon, setFavicon] = useState<string>("");

  useEffect(() => {
    fetch("/api/admin/branding/current", { headers: authHeaders() })
      .then(r => r.json())
      .then(j => {
        if (j && j.code === 0 && j.data) {
          setLogo(j.data.logo_data || "");
          setFavicon(j.data.favicon_data || "");
          form.setFieldsValue({
            site_name: j.data.site_name || "",
            primary_color: j.data.primary_color || "",
            login_subtitle: j.data.login_subtitle || "",
            show_subtitle: j.data.show_subtitle !== false,
            footer_text: j.data.footer_text || "",
          });
        }
      })
      .catch(() => {});
  }, []);

  const toDataUrl = (file: File): Promise<string> =>
    new Promise((resolve, reject) => {
      const fr = new FileReader();
      fr.onload = () => resolve(String(fr.result));
      fr.onerror = reject;
      fr.readAsDataURL(file);
    });

  const uploadProps = (setter: (v: string) => void) => ({
    accept: "image/*",
    showUploadList: false,
    beforeUpload: (file: File) => {
      if (file.size > 512 * 1024) {
        message.error("图片需 ≤ 512KB");
        return false;
      }
      toDataUrl(file).then(setter).catch(() => message.error("读取失败"));
      return false;
    },
  });

  const onSave = async (v: any) => {
    setLoading(true);
    try {
      const payload = {
        site_name: v.site_name || "",
        logo_data: logo,
        favicon_data: favicon,
        primary_color: v.primary_color || "",
        login_subtitle: v.login_subtitle || "",
        show_subtitle: v.show_subtitle !== false,
        footer_text: v.footer_text || "",
      };
      const r = await fetch("/api/admin/branding/save", {
        method: "POST",
        headers: { "Content-Type": "application/json", ...authHeaders() },
        body: JSON.stringify(payload),
      }).then(x => x.json());
      if (r.code === 0) {
        message.success("已保存");
      } else {
        message.error(r.message || "保存失败");
      }
    } catch (e: any) {
      message.error(e.message || "保存失败");
    } finally {
      setLoading(false);
    }
  };

  return (
    <div>
      <Title level={4} style={{ marginTop: 0 }}>品牌设置（白标）</Title>
      <Card size="small">
        <Form form={form} layout="vertical" onFinish={onSave} style={{ maxWidth: 640 }}>
          <Form.Item name="site_name" label="产品名（显示在控制台标题/登录页）">
            <Input placeholder="例如：ZephDesk Console" />
          </Form.Item>

          <Form.Item label="Logo（顶栏 / 登录页）">
            <Space direction="vertical">
              <Upload {...uploadProps(setLogo)}>
                <Button icon={<UploadOutlined />}>上传 Logo（≤512KB）</Button>
              </Upload>
              {logo && (
                <Space>
                  <img src={logo} alt="logo" style={{ maxHeight: 48, maxWidth: 200 }} />
                  <a style={{ color: "#ff4d4f" }} onClick={() => setLogo("")}>移除</a>
                </Space>
              )}
            </Space>
          </Form.Item>

          <Form.Item label="Favicon（浏览器标签图标）">
            <Space direction="vertical">
              <Upload {...uploadProps(setFavicon)}>
                <Button icon={<UploadOutlined />}>上传 Favicon（≤512KB）</Button>
              </Upload>
              {favicon && (
                <Space>
                  <img src={favicon} alt="favicon" style={{ maxHeight: 32, maxWidth: 32 }} />
                  <a style={{ color: "#ff4d4f" }} onClick={() => setFavicon("")}>移除</a>
                </Space>
              )}
            </Space>
          </Form.Item>

          <Form.Item name="primary_color" label="主色（#RRGGBB，留空用默认）">
            <Input placeholder="#1677ff" />
          </Form.Item>

          <Form.Item name="login_subtitle" label="登录页标语（副标题）">
            <Input placeholder="自建服务器控制台" />
          </Form.Item>

          <Form.Item name="show_subtitle" label="显示登录页标语" valuePropName="checked">
            <Switch />
          </Form.Item>

          <Form.Item>
            <Button type="primary" htmlType="submit" loading={loading}>保存</Button>
          </Form.Item>
        </Form>
      </Card>
    </div>
  );
}
