import { invoke, isTauri } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";

export interface DroppedFilePayload {
  file_name: string;
  path: string;
  size_bytes: number;
  content_base64: string;
}

export interface ReadDroppedFilesResult {
  files: DroppedFilePayload[];
  rejected: string[];
}

export async function readLocalFilesForCasParse(
  paths: string[],
): Promise<ReadDroppedFilesResult> {
  if (!isTauri()) {
    throw new Error("Tauri desktop runtime is required to read local paths.");
  }
  return invoke<ReadDroppedFilesResult>("read_local_files_for_cas_parse_cmd", { paths });
}

export async function promptSavePath(
  defaultPath: string,
  filterName: string,
  extensions: string[],
): Promise<string | null> {
  if (!isTauri()) {
    return defaultPath;
  }
  const picked = await save({
    defaultPath,
    filters: [{ name: filterName, extensions }],
  });
  return typeof picked === "string" && picked.trim() ? picked : null;
}

export async function writeBinaryExportFile(
  targetPath: string,
  contentBase64: string,
): Promise<string> {
  if (!isTauri()) {
    throw new Error("Tauri desktop runtime is required to save export files.");
  }
  return invoke<string>("write_binary_export_file_cmd", {
    targetPath,
    contentBase64,
  });
}

export async function exportHtmlToPdfFile(
  htmlContent: string,
  targetPath: string,
): Promise<string> {
  if (!isTauri()) {
    throw new Error("NO_HEADLESS_BROWSER_AVAILABLE");
  }
  return invoke<string>("export_html_to_pdf_file_cmd", {
    htmlContent,
    targetPath,
  });
}
