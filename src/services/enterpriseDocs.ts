import { invoke, isTauri } from "@tauri-apps/api/core";

export interface EnterpriseDocRecord {
  id: string;
  title: string;
  category: string;
  customer_or_market: string | null;
  version: string | null;
  effective_date: string | null;
  summary: string | null;
  content_markdown: string;
  attachment_name: string | null;
  attachment_rel_path: string | null;
  attachment_size_bytes: number | null;
  created_at: string;
  updated_at: string;
}

export interface EnterpriseDocSummary {
  id: string;
  title: string;
  category: string;
  customer_or_market: string | null;
  version: string | null;
  effective_date: string | null;
  summary: string | null;
  attachment_name: string | null;
  attachment_size_bytes: number | null;
  updated_at: string;
}

export interface EnterpriseDocListResponse {
  items: EnterpriseDocSummary[];
  categories: string[];
  total_count: number;
}

export interface SaveEnterpriseDocInput {
  id?: string | null;
  title: string;
  category: string;
  customer_or_market?: string | null;
  version?: string | null;
  effective_date?: string | null;
  summary?: string | null;
  content_markdown: string;
}

export interface ImportEnterpriseDocFileInput {
  file_name: string;
  content_base64: string;
  category?: string | null;
  customer_or_market?: string | null;
  version?: string | null;
}

export const PRESET_ENTERPRISE_CATEGORIES = [
  "冲突矿产",
  "保证书与声明",
  "客户规范与标准",
  "检测与认证报告",
  "其他合规文件",
] as const;

function ensureDesktopRuntime(): void {
  if (!isTauri()) {
    throw new Error("企业法规库需在桌面应用环境中运行");
  }
}

export async function listEnterpriseDocs(
  category?: string | null,
  keyword?: string | null,
): Promise<EnterpriseDocListResponse> {
  if (!isTauri()) {
    return { items: [], categories: [], total_count: 0 };
  }
  return invoke<EnterpriseDocListResponse>("list_enterprise_docs_cmd", {
    category: category || null,
    keyword: keyword?.trim() || null,
  });
}

export async function getEnterpriseDoc(docId: string): Promise<EnterpriseDocRecord | null> {
  ensureDesktopRuntime();
  return invoke<EnterpriseDocRecord | null>("get_enterprise_doc_cmd", { docId });
}

export async function saveEnterpriseDoc(
  input: SaveEnterpriseDocInput,
): Promise<EnterpriseDocRecord> {
  ensureDesktopRuntime();
  return invoke<EnterpriseDocRecord>("save_enterprise_doc_cmd", { input });
}

export async function importEnterpriseDocFile(
  input: ImportEnterpriseDocFileInput,
): Promise<EnterpriseDocRecord> {
  ensureDesktopRuntime();
  return invoke<EnterpriseDocRecord>("import_enterprise_doc_file_cmd", { input });
}

export async function deleteEnterpriseDoc(docId: string): Promise<boolean> {
  ensureDesktopRuntime();
  return invoke<boolean>("delete_enterprise_doc_cmd", { docId });
}

export async function openEnterpriseDocAttachment(docId: string): Promise<void> {
  ensureDesktopRuntime();
  await invoke("open_enterprise_doc_attachment_cmd", { docId });
}

export function fileToBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const result = typeof reader.result === "string" ? reader.result : "";
      const commaIdx = result.indexOf(",");
      resolve(commaIdx >= 0 ? result.slice(commaIdx + 1) : result);
    };
    reader.onerror = () => reject(new Error(`读取本地文件 ${file.name} 失败`));
    reader.readAsDataURL(file);
  });
}
