import React, { useEffect, useState, useCallback } from "react";
import { Card, Table, Typography, Button, message } from "antd";
import { BookOutlined, ReloadOutlined } from "@ant-design/icons";

const __S = (k: string) => (a: any, b: any) => String(a[k] ?? "").localeCompare(String(b[k] ?? ""));
const __N = (k: string) => (a: any, b: any) => (Number(a[k] || 0)) - (Number(b[k] || 0));
const __B = (k: string) => (a: any, b: any) => (a[k] ? 1 : 0) - (b[k] ? 1 : 0);
const { Title } = Typography;

export default function UserAddressBook() {
  const [data, setData] = useState<any[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const res: any = await fetch("/api/user/address_books?page=1&page_size=500", {
        headers: { Authorization: `Bearer ${localStorage.getItem("rd-token") || ""}` },
      }).then(r => r.json());
      if (res.code === 0) { setData(res.data.list || []); setTotal(res.data.total || 0); }
      else message.error(res.message || "加载失败");
    } catch (e: any) { message.error(e.message || "加载失败"); }
    finally { setLoading(false); }
  }, []);

  useEffect(() => { load(); }, []);

  return (
    <div>
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 12 }}>
        <Title level={4} style={{ margin: 0 }}><BookOutlined /> 我的地址簿（{total}）</Title>
        <Button icon={<ReloadOutlined />} onClick={load}>刷新</Button>
      </div>
      <Card bodyStyle={{ padding: 0 }}>
        <Table rowKey="row_id" dataSource={data} loading={loading} pagination={false} size="middle"
          columns={[
            { title: "ID", dataIndex: "id", sorter: __N("id"), width: 130 },
            { title: "主机名", dataIndex: "hostname", sorter: __S("hostname") },
            { title: "别名", dataIndex: "alias", sorter: __S("alias") },
            { title: "用户名", dataIndex: "username", sorter: __S("username") },
          ] as any} />
      </Card>
    </div>
  );
}
