import { invoke, isTauri } from "@tauri-apps/api/core";

export interface WebServerStatus {
  running: boolean;
  host: string;
  port: number;
  allow_lan: boolean;
  local_url: string | null;
  lan_url: string | null;
  web_dir_ready: boolean;
  web_dir_path: string | null;
  data_dir: string;
  last_error: string | null;
}

export function normalizeWebPort(raw: string | number): number | null {
  const num = typeof raw === "number" ? raw : Number.parseInt(raw.trim(), 10);
  if (!Number.isInteger(num) || num < 1024 || num > 65535) {
    return null;
  }
  return num;
}

export async function getWebServerStatus(): Promise<WebServerStatus> {
  if (!isTauri()) {
    throw new Error("仅桌面客户端支持托管 Web 服务");
  }
  return invoke<WebServerStatus>("get_web_server_status");
}

export async function startWebServer(
  port: number,
  allowLan: boolean,
): Promise<WebServerStatus> {
  if (!isTauri()) {
    throw new Error("仅桌面客户端支持启动 Web 服务");
  }
  return invoke<WebServerStatus>("start_web_server", { port, allowLan });
}

export async function stopWebServer(): Promise<WebServerStatus> {
  if (!isTauri()) {
    throw new Error("仅桌面客户端支持停止 Web 服务");
  }
  return invoke<WebServerStatus>("stop_web_server");
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!isTauri()) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  await invoke("open_external_url", { url });
}
