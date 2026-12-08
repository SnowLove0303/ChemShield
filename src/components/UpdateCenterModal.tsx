import { useEffect, useState } from "react";
import {
  Check,
  CheckCircle2,
  ChevronDown,
  ChevronRight,
  Copy,
  Download,
  ExternalLink,
  RefreshCw,
  Settings2,
  WifiOff,
  X,
} from "lucide-react";
import {
  GITHUB_RELEASES_URL,
  type AppUpdateCheckResult,
  type AppUpdateProgress,
  type RuleUpdateCheckResult,
  type SyncStatusSummary,
  listenAppUpdateProgress,
} from "../services/sync";

export interface UpdateCenterModalProps {
  open: boolean;
  status: SyncStatusSummary | null;
  ruleCheck: RuleUpdateCheckResult | null;
  appCheck: AppUpdateCheckResult | null;
  checking: boolean;
  syncingRules: boolean;
  installingApp: boolean;
  savingPrefs: boolean;
  feedbackMsg: string | null;
  errorMsg: string | null;
  onClose: () => void;
  onCheckAll: () => void;
  onApplyRules: () => void;
  onInstallApp: () => void;
  onSavePreferences: (autoSync: boolean, customBaseUrl: string | null) => void;
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function UpdateCenterModal({
  open,
  status,
  ruleCheck,
  appCheck,
  checking,
  syncingRules,
  installingApp,
  savingPrefs,
  feedbackMsg,
  errorMsg,
  onClose,
  onCheckAll,
  onApplyRules,
  onInstallApp,
  onSavePreferences,
}: UpdateCenterModalProps) {
  const [autoSync, setAutoSync] = useState<boolean>(status?.auto_sync_rules ?? true);
  const [customSource, setCustomSource] = useState<string>(status?.custom_source_base_url ?? "");
  const [settingsOpen, setSettingsOpen] = useState<boolean>(false);
  const [downloadProgress, setDownloadProgress] = useState<AppUpdateProgress | null>(null);
  const [copiedUrl, setCopiedUrl] = useState<boolean>(false);

  useEffect(() => {
    setAutoSync(status?.auto_sync_rules ?? true);
    setCustomSource(status?.custom_source_base_url ?? "");
  }, [status?.auto_sync_rules, status?.custom_source_base_url, open]);

  useEffect(() => {
    if (!open) {
      setDownloadProgress(null);
      setSettingsOpen(false);
      return;
    }
    let unlisten: (() => void) | undefined;
    listenAppUpdateProgress((prog) => setDownloadProgress(prog)).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const handleKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", handleKey);
    return () => window.removeEventListener("keydown", handleKey);
  }, [open, onClose]);

  if (!open) return null;

  const isInstalled = (status?.runtime_mode ?? appCheck?.runtime_mode) === "installed";
  const pendingCount =
    (ruleCheck?.pending_regulations.length ?? 0) + (ruleCheck?.catalog_update_available ? 1 : 0);
  const progressPct =
    downloadProgress && downloadProgress.total && downloadProgress.total > 0
      ? Math.min(100, Math.round((downloadProgress.downloaded / downloadProgress.total) * 100))
      : null;
  const currentVersion = appCheck?.current_version ?? status?.app_version ?? "1.0.6";
  const portableDownloadUrl = GITHUB_RELEASES_URL;
  const copyTargetUrl = appCheck?.download_url ?? GITHUB_RELEASES_URL;

  const handleCopyDownloadUrl = async () => {
    try {
      await navigator.clipboard.writeText(copyTargetUrl);
      setCopiedUrl(true);
      window.setTimeout(() => setCopiedUrl(false), 1800);
    } catch {
      // Clipboard write unavailable in restricted context
    }
  };

  return (
    <div
      className="cas-modal-backdrop"
      role="presentation"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className="cas-modal-dialog upd-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="upd-modal-title"
      >
        <div className="cas-modal-header">
          <div className="cas-modal-title-group">
            <h2 id="upd-modal-title" className="upd-title">更新中心</h2>
            <span className="upd-mode-label">
              v{currentVersion} · {isInstalled ? "安装版" : "便携版"}
            </span>
          </div>
          <div className="upd-header-actions">
            <button
              type="button"
              className="upd-btn upd-btn-secondary"
              disabled={checking || syncingRules || installingApp}
              onClick={onCheckAll}
            >
              <RefreshCw size={13} className={checking ? "upd-spin" : ""} aria-hidden="true" />
              <span>{checking ? "检查中…" : "检查"}</span>
            </button>
            <button
              type="button"
              className="cas-modal-close"
              aria-label="关闭"
              onClick={onClose}
            >
              <X size={16} aria-hidden="true" />
            </button>
          </div>
        </div>

        <div className="cas-modal-body upd-body">
          {feedbackMsg && <div className="upd-alert upd-alert-ok">{feedbackMsg}</div>}
          {errorMsg && <div className="upd-alert upd-alert-err">{errorMsg}</div>}

          <section className="upd-section" aria-label="法规库">
            <div className="upd-section-head">
              <div className="upd-row-info">
                <h3 className="upd-section-title">法规库</h3>
                <span className="upd-meta-line">{status?.local_pack_count ?? 12} 部</span>
              </div>
              {ruleCheck && !ruleCheck.reachable ? (
                <span
                  className="upd-state-text upd-state-offline"
                  title={ruleCheck.offline_reason ?? "无法连接更新源"}
                >
                  <WifiOff size={13} aria-hidden="true" />
                  <span>离线</span>
                </span>
              ) : pendingCount > 0 ? (
                <button
                  type="button"
                  className="upd-btn upd-btn-primary"
                  disabled={syncingRules || checking}
                  onClick={onApplyRules}
                >
                  <Download size={13} aria-hidden="true" />
                  <span>{syncingRules ? "更新中…" : `同步 (${pendingCount})`}</span>
                </button>
              ) : (
                <span className="upd-state-text upd-state-ok">
                  <CheckCircle2 size={13} aria-hidden="true" />
                  <span>已是最新</span>
                </span>
              )}
            </div>

            {ruleCheck && (ruleCheck.pending_regulations.length > 0 || ruleCheck.catalog_update_available) && (
              <ul className="upd-list">
                {ruleCheck.pending_regulations.map((item) => (
                  <li key={item.code} className="upd-list-item">
                    <span className="upd-item-name">{item.name_zh}</span>
                    <span className="upd-item-meta">{item.update_kind === "NEW" ? "新增" : "更新"}</span>
                  </li>
                ))}
                {ruleCheck.catalog_update_available && (
                  <li className="upd-list-item">
                    <span className="upd-item-name">CAS 中文词典</span>
                    <span className="upd-item-meta">更新</span>
                  </li>
                )}
              </ul>
            )}
          </section>

          <section className="upd-section" aria-label="客户端">
            <div className="upd-section-head">
              <div className="upd-row-info">
                <h3 className="upd-section-title">客户端</h3>
                <span className="upd-meta-line">
                  v{currentVersion}
                  {appCheck?.available && appCheck.latest_version ? ` → v${appCheck.latest_version}` : ""}
                </span>
              </div>
              {appCheck?.available ? (
                isInstalled ? (
                  <button
                    type="button"
                    className="upd-btn upd-btn-primary"
                    disabled={installingApp}
                    onClick={onInstallApp}
                  >
                    <Download size={13} aria-hidden="true" />
                    <span>{installingApp ? "下载中…" : "更新并重启"}</span>
                  </button>
                ) : (
                  <div className="upd-header-actions">
                    <button
                      type="button"
                      className="upd-btn upd-btn-secondary"
                      title="复制新版安装包链接"
                      onClick={() => void handleCopyDownloadUrl()}
                    >
                      {copiedUrl ? <Check size={13} aria-hidden="true" /> : <Copy size={13} aria-hidden="true" />}
                      <span>{copiedUrl ? "已复制" : "复制链接"}</span>
                    </button>
                    <a
                      className="upd-btn upd-btn-primary"
                      href={portableDownloadUrl}
                      target="_blank"
                      rel="noreferrer"
                    >
                      <ExternalLink size={13} aria-hidden="true" />
                      <span>前往下载</span>
                    </a>
                  </div>
                )
              ) : appCheck?.offline_reason ? (
                <span
                  className="upd-state-text upd-state-offline"
                  title={appCheck.offline_reason}
                >
                  <WifiOff size={13} aria-hidden="true" />
                  <span>离线</span>
                </span>
              ) : (
                <span className="upd-state-text upd-state-ok">
                  <CheckCircle2 size={13} aria-hidden="true" />
                  <span>已是最新</span>
                </span>
              )}
            </div>
            {installingApp && downloadProgress && (
              <div className="upd-progress-wrap">
                <div className="upd-progress-bar">
                  <div
                    className="upd-progress-fill"
                    style={{ width: `${progressPct ?? 35}%` }}
                  />
                </div>
                <span className="upd-meta-line">
                  {formatBytes(downloadProgress.downloaded)}
                  {downloadProgress.total ? ` / ${formatBytes(downloadProgress.total)} (${progressPct}%)` : ""}
                </span>
              </div>
            )}
          </section>

          <div className="upd-settings-wrap">
            <button
              type="button"
              className="upd-settings-toggle"
              aria-expanded={settingsOpen}
              onClick={() => setSettingsOpen((prev) => !prev)}
            >
              <Settings2 size={13} aria-hidden="true" />
              <span>更新设置</span>
              {settingsOpen ? (
                <ChevronDown size={13} aria-hidden="true" />
              ) : (
                <ChevronRight size={13} aria-hidden="true" />
              )}
            </button>

            {settingsOpen && (
              <div className="upd-settings-panel">
                <label className="upd-checkbox-row">
                  <input
                    type="checkbox"
                    checked={autoSync}
                    onChange={(e) => setAutoSync(e.target.checked)}
                  />
                  <span>启动时自动检查更新</span>
                </label>
                <div className="upd-input-row">
                  <input
                    id="upd-custom-source"
                    type="url"
                    aria-label="自定义镜像源"
                    className="upd-input"
                    value={customSource}
                    onChange={(e) => setCustomSource(e.target.value)}
                    placeholder="自定义镜像源（可选）"
                  />
                  <button
                    type="button"
                    className="upd-btn upd-btn-secondary"
                    disabled={savingPrefs}
                    onClick={() => onSavePreferences(autoSync, customSource.trim() || null)}
                  >
                    {savingPrefs ? "保存中…" : "保存"}
                  </button>
                </div>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
