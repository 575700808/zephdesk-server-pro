// 全站品牌配置：启动时从 /api/branding 读，应用到 document.title / favicon / 主色
export interface Branding {
  site_name: string;
  logo_data: string;
  favicon_data: string;
  primary_color: string;
  login_subtitle: string;
  show_subtitle: boolean;
  footer_text: string;
}

let current: Branding | null = null;

export function getBranding(): Branding | null {
  return current;
}

export async function loadBranding(): Promise<Branding | null> {
  try {
    const r = await fetch("/api/branding", { headers: {} });
    const j = await r.json();
    if (j && j.code === 0 && j.data) {
      current = j.data as Branding;
      applyBranding(current);
      return current;
    }
  } catch {}
  return null;
}

export function applyBranding(b: Branding | null) {
  if (!b) return;
  if (b.site_name) {
    document.title = b.site_name;
  }
  if (b.favicon_data) {
    let link = document.querySelector<HTMLLinkElement>('link[rel="icon"]');
    if (!link) {
      link = document.createElement("link");
      link.rel = "icon";
      document.head.appendChild(link);
    }
    link.href = b.favicon_data;
  }
  if (b.primary_color) {
    document.documentElement.style.setProperty("--brand-primary", b.primary_color);
  }
}
