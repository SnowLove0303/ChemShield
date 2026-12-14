import { useEffect, useState } from "react";
import { Check, Copy, ExternalLink, Globe, Play, Square, X } from "lucide-react";
import {
  getWebServerStatus,
  normalizeWebPort,
  openExternalUrl,
  startWebServer,
  stopWebServer,
  type WebServerStatus,
} from "../services/webServer";

export type SettingsTabId = "web";

interface SettingsTabMeta {
  id: SettingsTabId;
  label: string;
  icon: typeof Globe;
}

const SETTINGS_TABS: ReadonlyArray<SettingsTabMeta> = [
  { id: "web", label: "Web 服务", icon: Globe },
];

export interface SettingsModalProps {
  open: boolean;
  initialTab?: SettingsTabId;
  webStatus: WebServerStatus | null;
  onWebStatusChange: (next: WebServerStatus) => void;
  onClose: () => void;
}

export function SettingsModal({
  open,
  initialTab = "web",
  webStatus,
  onWebStatusChange,
  onClose,
}: SettingsModalProps) {
  const [activeTab, setActiveTab] = useState<SettingsTabId>(initialTab);
  const [portInput, setPortInput] = useState<string>(String(webStatus?.port ?? 18080));
  const [allowLan, setAllowLan] = useState<boolean>(webStatus?.allow_lan ?? true);
  const [busy, setBusy] = useState<boolean>(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [copiedKey, setCopiedKey] = useState<"local" | "lan" | null>(null);

  useEffect(() => {
    if (!open) return;
    setActiveTab(initialTab);
    setErrorMsg(null);
    void getWebServerStatus()
      .then((next) => {
        onWebStatusChange(next);
        setPortInput(String(next.port));
        setAllowLan(next.allow_lan);
      })
      .catch((err: unknown) => {
        setErrorMsg(err instanceof Error ? err.message : String(err));
      });
  }, [open, initialTab, onWebStatusChange]);

  useEffect(() => {
    if (!open) return;
    const handleKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onClose();
      }
    };
    window.addEventListener("keydown", handleKey);
    return () => window.removeEventListener("keydown", handleKey);
  }, [open, onClose]);

  if (!open) {
    return null;
  }

  const running = Boolean(webStatus?.running);

  const handleToggleStart = async () => {
    if (busy) return;
    setErrorMsg(null);

    if (running) {
      setBusy(true);
      try {
        const next = await stopWebServer();
        onWebStatusChange(next);
      } catch (err: unknown) {
        setErrorMsg(err instanceof Error ? err.message : String(err));
      } finally {
        setBusy(false);
      }
      return;
    }

    const parsedPort = normalizeWebPort(portInput);
    if (parsedPort === null) {
      setErrorMsg("请输入 1024 至 65535 之间的有效端口号");
      return;
    }

    setBusy(true);
    try {
      const next = await startWebServer(parsedPort, allowLan);
      onWebStatusChange(next);
      setPortInput(String(next.port));
      setAllowLan(next.allow_lan);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleCopyUrl = async (key: "local" | "lan", url: string) => {
    try {
      await navigator.clipboard.writeText(url);
      setCopiedKey(key);
      window.setTimeout(() => setCopiedKey(null), 1600);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? `复制失败：${err.message}` : "复制链接失败");
    }
  };

  const handleOpenUrl = async (url: string) => {
    setErrorMsg(null);
    try {
      await openExternalUrl(url);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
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
        className="cas-modal-dialog settings-modal-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="settings-modal-title"
      >
        <div className="cas-modal-header">
          <div className="cas-modal-title-group">
            <h2 id="settings-modal-title" className="cas-modal-title">
              系统设置
            </h2>
          </div>
          <button
            type="button"
            className="cas-modal-close"
            aria-label="关闭设置弹窗"
            onClick={onClose}
          >
            <X size={16} strokeWidth={1.75} aria-hidden="true" />
          </button>
        </div>

        <div className="settings-modal-shell">
          <nav className="settings-modal-nav" aria-label="设置分类">
            {SETTINGS_TABS.map((tab) => {
              const Icon = tab.icon;
              const active = activeTab === tab.id;
              return (
                <button
                  key={tab.id}
                  type="button"
                  className="settings-nav-item"
                  aria-current={active ? "page" : undefined}
                  onClick={() => setActiveTab(tab.id)}
                >
                  <Icon size={15} strokeWidth={1.75} aria-hidden="true" />
                  <span>{tab.label}</span>
                  {tab.id === "web" && running && (
                    <span className="settings-nav-dot" aria-label="运行中" />
                  )}
                </button>
              );
            })}
          </nav>

          <div className="settings-modal-content">
            {activeTab === "web" && (
              <div className="settings-pane">
                <div className="settings-pane-head">
                  <div>
                    <h3 className="settings-pane-title">快速启动 Web 筛查服务</h3>
                    <p className="settings-pane-desc">
                      一键开启浏览器访问入口，仅开放 CAS 录入识别、通用法规比对与即时报告导出。
                    </p>
                  </div>
                  <span
                    className="settings-status-pill"
                    data-running={running ? "true" : "false"}
                  >
                    {running ? "运行中" : "未启动"}
                  </span>
                </div>

                {errorMsg && (
                  <div className="cas-error-notice" role="alert">
                    {errorMsg}
                  </div>
                )}

                {!errorMsg && webStatus?.last_error && (
                  <div className="cas-error-notice" role="alert">
                    {webStatus.last_error}
                  </div>
                )}

                {webStatus && !webStatus.web_dir_ready && (
                  <div className="cas-error-notice" role="alert">
                    当前未检测到 Web 前端构建目录（web/ 或 dist-web/），请确认安装包资源完整或先执行 Web 构建。
                  </div>
                )}

                <div className="settings-form-grid">
                  <label className="upd-field">
                    <span className="upd-field-label">监听端口</span>
                    <input
                      type="number"
                      min={1024}
                      max={65535}
                      className="prj-input"
                      value={portInput}
                      disabled={running || busy}
                      onChange={(e) => setPortInput(e.target.value)}
                    />
                  </label>

                  <label className="settings-checkbox-row">
                    <input
                      type="checkbox"
                      checked={allowLan}
                      disabled={running || busy}
                      onChange={(e) => setAllowLan(e.target.checked)}
                    />
                    <span>允许局域网其他设备通过内网 IP 访问（0.0.0.0）</span>
                  </label>
                </div>

                <div className="settings-action-row">
                  <button
                    type="button"
                    className={running ? "cas-secondary-btn settings-stop-btn" : "cas-primary-btn"}
                    disabled={busy || (!running && webStatus?.web_dir_ready === false)}
                    onClick={() => void handleToggleStart()}
                  >
                    {running ? (
                      <>
                        <Square size={14} strokeWidth={1.75} aria-hidden="true" />
                        <span>{busy ? "停止中…" : "停止 Web 服务"}</span>
                      </>
                    ) : (
                      <>
                        <Play size={14} strokeWidth={1.75} aria-hidden="true" />
                        <span>{busy ? "启动中…" : "一键启动 Web 服务"}</span>
                      </>
                    )}
                  </button>
                </div>

                {running && webStatus?.local_url && (
                  <div className="settings-links-card">
                    <div className="settings-link-row">
                      <span className="settings-link-label">本机地址</span>
                      <code className="settings-link-url">{webStatus.local_url}</code>
                      <div className="settings-link-actions">
                        <button
                          type="button"
                          className="cas-mini-btn"
                          onClick={() => void handleCopyUrl("local", webStatus.local_url!)}
                        >
                          {copiedKey === "local" ? (
                            <Check size={12} strokeWidth={2} aria-hidden="true" />
                          ) : (
                            <Copy size={12} strokeWidth={1.75} aria-hidden="true" />
                          )}
                          <span>{copiedKey === "local" ? "已复制" : "复制"}</span>
                        </button>
                        <button
                          type="button"
                          className="cas-mini-btn"
                          onClick={() => void handleOpenUrl(webStatus.local_url!)}
                        >
                          <ExternalLink size={12} strokeWidth={1.75} aria-hidden="true" />
                          <span>打开</span>
                        </button>
                      </div>
                    </div>

                    {webStatus.lan_url && (
                      <div className="settings-link-row">
                        <span className="settings-link-label">局域网地址</span>
                        <code className="settings-link-url">{webStatus.lan_url}</code>
                        <div className="settings-link-actions">
                          <button
                            type="button"
                            className="cas-mini-btn"
                            onClick={() => void handleCopyUrl("lan", webStatus.lan_url!)}
                          >
                            {copiedKey === "lan" ? (
                              <Check size={12} strokeWidth={2} aria-hidden="true" />
                            ) : (
                              <Copy size={12} strokeWidth={1.75} aria-hidden="true" />
                            )}
                            <span>{copiedKey === "lan" ? "已复制" : "复制"}</span>
                          </button>
                          <button
                            type="button"
                            className="cas-mini-btn"
                            onClick={() => void handleOpenUrl(webStatus.lan_url!)}
                          >
                            <ExternalLink size={12} strokeWidth={1.75} aria-hidden="true" />
                            <span>打开</span>
                          </button>
                        </div>
                      </div>
                    )}
                  </div>
                )}

                <div className="prj-sanitized-banner">
                  数据安全隔离：桌面端启动的 Web 服务使用独立通用数据区（仅含内置通用层法律法规与 CAS 名录），绝不暴露桌面项目记录、历史配方及企业法规库；关闭本客户端时服务将自动停止并释放端口。
                </div>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
