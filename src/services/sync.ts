import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export interface SyncStatusSummary {
  app_version: string;
  runtime_mode: "installed" | "portable" | string;
  data_dir: string;
  last_checked_at: string | null;
  last_synced_at: string | null;
  auto_sync_rules: boolean;
  custom_source_base_url: string | null;
  default_sources: string[];
  updater_endpoints: string[];
  local_pack_count: number;
}

export interface PendingRegulationUpdate {
  code: string;
  name_zh: string;
  current_version: string | null;
  remote_version: string;
  current_rule_count: number | null;
  remote_rule_count: number;
  update_kind: "NEW" | "UPDATE" | string;
}

export interface RuleUpdateCheckResult {
  reachable: boolean;
  active_source: string | null;
  offline_reason: string | null;
  checked_at: string;
  up_to_date: boolean;
  pending_regulations: PendingRegulationUpdate[];
  catalog_update_available: boolean;
  remote_manifest_generated_at: string | null;
}

export interface RuleUpdateApplyResult {
  applied_regulations: string[];
  catalog_rows_synced: number;
  active_source: string;
  synced_at: string;
  status: SyncStatusSummary;
}

export interface AppUpdateCheckResult {
  current_version: string;
  runtime_mode: "installed" | "portable" | string;
  available: boolean;
  latest_version: string | null;
  download_url: string | null;
  notes: string | null;
  pub_date: string | null;
  offline_reason: string | null;
}

export interface AppUpdateProgress {
  downloaded: number;
  total: number | null;
}

export const GITHUB_RELEASES_URL =
  "https://github.com/SnowLove0303/ChemShield/releases/latest";

const PREVIEW_STATUS: SyncStatusSummary = {
  app_version: "1.0.6",
  runtime_mode: "portable",
  data_dir: "",
  last_checked_at: null,
  last_synced_at: null,
  auto_sync_rules: true,
  custom_source_base_url: null,
  default_sources: [],
  updater_endpoints: [],
  local_pack_count: 12,
};

export async function getSyncStatus(): Promise<SyncStatusSummary> {
  if (!isTauri()) {
    return PREVIEW_STATUS;
  }
  return invoke<SyncStatusSummary>("get_sync_status");
}

export async function saveSyncPreferences(
  autoSyncRules: boolean,
  customSourceBaseUrl: string | null,
): Promise<SyncStatusSummary> {
  if (!isTauri()) {
    return {
      ...PREVIEW_STATUS,
      auto_sync_rules: autoSyncRules,
      custom_source_base_url: customSourceBaseUrl,
    };
  }
  return invoke<SyncStatusSummary>("save_sync_preferences", {
    autoSyncRules,
    customSourceBaseUrl,
  });
}

export async function checkRuleUpdates(): Promise<RuleUpdateCheckResult> {
  if (!isTauri()) {
    return {
      reachable: false,
      active_source: null,
      offline_reason: "仅桌面应用支持在线检查更新",
      checked_at: "",
      up_to_date: true,
      pending_regulations: [],
      catalog_update_available: false,
      remote_manifest_generated_at: null,
    };
  }
  return invoke<RuleUpdateCheckResult>("check_rule_updates");
}

export async function applyRuleUpdates(): Promise<RuleUpdateApplyResult> {
  if (!isTauri()) {
    throw new Error("仅桌面应用支持执行在线热更新");
  }
  return invoke<RuleUpdateApplyResult>("apply_rule_updates");
}

export async function checkAppUpdate(): Promise<AppUpdateCheckResult> {
  if (!isTauri()) {
    return {
      current_version: "1.0.6",
      runtime_mode: "portable",
      available: false,
      latest_version: null,
      download_url: null,
      notes: null,
      pub_date: null,
      offline_reason: "仅桌面应用支持检测软件升级",
    };
  }
  return invoke<AppUpdateCheckResult>("check_app_update");
}

export async function installAppUpdate(): Promise<boolean> {
  if (!isTauri()) {
    throw new Error("仅桌面应用支持在线安装升级");
  }
  return invoke<boolean>("install_app_update");
}

export async function listenAppUpdateProgress(
  handler: (progress: AppUpdateProgress) => void,
): Promise<UnlistenFn> {
  if (!isTauri()) {
    return () => {};
  }
  return listen<AppUpdateProgress>("app-update-progress", (event) => {
    handler(event.payload);
  });
}
