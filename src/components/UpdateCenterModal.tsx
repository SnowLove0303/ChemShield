import { useEffect, useState } from "react";
import { CheckCircle2, Download, ExternalLink, RefreshCw, Settings2, WifiOff, X } from "lucide-react";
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
  const [autoSync, setAutoSync] = useState<boolean>(status?.auto_sync_rules ?? false);
  const [customSource, setCustomSource] = useState<string>(status?.custom_source_base_url ?? "");
  const [downloadProgress, setDownloadProgress] = useState<AppUpdateProgress | null>(null);

  useEffect(() => {
    setAutoSync(status?.auto_sync_rules ?? false);
    setCustomSource(status?.custom_source_base_url ?? "");
  }, [status?.auto_sync_rules, status?.custom_source_base_url, open]);

  useEffect(() => {
    if (!open) {
      setDownloadProgress(null);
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
            <h2 id="upd-modal-title" className="upd-title">版本与在线更新</h2>
            <span className="upd-mode-label">
              v{status?.app_version ?? "1.0.0"} · {isInstalled ? "安装版" : "便携版"}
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
              <span>{checking ? "检查中…" : "立即检查"}</span>
            </button>
            <button
              type="button"
              className="cas-modal-close"
              aria-label="关闭更新中心"
              onClick={onClose}
            >
              <X size={16} aria-hidden="true" />
            </button>
          </div>
        </div>

        <div className="cas-modal-body upd-body">
          {feedbackMsg && <div className="upd-alert upd-alert-ok">{feedbackMsg}</div>}
          {errorMsg && <div className="upd-alert upd-alert-err">{errorMsg}</div>}

          <section className="upd-section" aria-label="法规库与词典">
            <div className="upd-section-head">
              <div>
                <h3 className="upd-section-title">法规库与词典</h3>
                <div className="upd-meta-line">
                  已载入 {status?.local_pack_count ?? 5} 部法规
                  {status?.last_synced_at ? ` · 上次同步 ${status.last_synced_at}` : ""}
                </div>
              </div>
              {ruleCheck && !ruleCheck.reachable ? (
                <span className="upd-state-text upd-state-offline">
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
                  <span>{syncingRules ? "同步中…" : `同步更新 (${pendingCount})`}</span>
                </button>
              ) : (
                <span className="upd-state-text upd-state-ok">
                  <CheckCircle2 size={13} aria-hidden="true" />
                  <span>已是最新</span>
                </span>
              )}
            </div>

            {ruleCheck && !ruleCheck.reachable && (
              <div className="upd-source-note">无法连接更新源</div>
            )}

            {ruleCheck && (ruleCheck.pending_regulations.length > 0 || ruleCheck.catalog_update_available) && (
              <ul className="upd-list">
                {ruleCheck.pending_regulations.map((item) => (
                  <li key={item.code} className="upd-list-item">
                    <span className="upd-item-name">
                      [{item.update_kind === "NEW" ? "新增" : "更新"}] {item.name_zh}
                    </span>
                    <span className="upd-item-meta">{item.remote_rule_count} 条规则</span>
                  </li>
                ))}
                {ruleCheck.catalog_update_available && (
                  <li className="upd-list-item">
                    <span className="upd-item-name">CAS 中文词典</span>
                    <span className="upd-item-meta">待更新</span>
                  </li>
                )}
              </ul>
            )}
          </section>

          <section className="upd-section" aria-label="客户端软件">
            <div className="upd-section-head">
              <div>
                <h3 className="upd-section-title">客户端软件</h3>
                <div className="upd-meta-line">
                  v{appCheck?.current_version ?? status?.app_version ?? "1.0.2"}
                  {appCheck?.available && appCheck.latest_version
                    ? ` · 新版 v${appCheck.latest_version}`
                    : ""}
                </div>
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
                    <span>{installingApp ? "下载安装中…" : "更新并重启"}</span>
                  </button>
                ) : (
                  <a
                    className="upd-btn upd-btn-secondary"
                    href={GITHUB_RELEASES_URL}
                    target="_blank"
                    rel="noreferrer"
                  >
                    <ExternalLink size={13} aria-hidden="true" />
                    <span>前往下载</span>
                  </a>
                )
              ) : (
                <span className="upd-state-text">
                  {appCheck?.offline_reason ? "未检测到新版" : "已是最新"}
                </span>
              )}
            </div>
            {appCheck?.available && appCheck.notes && (
              <div className="upd-notes">{appCheck.notes}</div>
            )}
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

          <section className="upd-section" aria-label="设置">
            <div className="upd-section-head">
              <div className="upd-title-inline">
                <Settings2 size={14} aria-hidden="true" />
                <h3 className="upd-section-title">设置</h3>
              </div>
            </div>
            <label className="upd-checkbox-row">
              <input
                type="checkbox"
                checked={autoSync}
                onChange={(e) => setAutoSync(e.target.checked)}
              />
              <span>启动时自动检查法规更新</span>
            </label>
            <div className="upd-field">
              <label htmlFor="upd-custom-source" className="upd-field-label">
                自定义镜像源（可选）
              </label>
              <div className="upd-input-row">
                <input
                  id="upd-custom-source"
                  type="url"
                  className="upd-input"
                  value={customSource}
                  onChange={(e) => setCustomSource(e.target.value)}
                  placeholder="留空使用默认源"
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
          </section>
        </div>
      </div>
    </div>
  );
}
