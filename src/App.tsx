import { useCallback, useEffect, useState } from "react";
import { RefreshCw, Settings } from "lucide-react";
import { BrandWordmark } from "./components/BrandWordmark";
import { CasCheckView } from "./components/CasCheckView";
import { CasLookupView } from "./components/CasLookupView";
import { EnterpriseDocsView } from "./components/EnterpriseDocsView";
import { ProjectRecordsView } from "./components/ProjectRecordsView";
import { RegulationLibraryView } from "./components/RegulationLibraryView";
import { SidebarNav } from "./components/SidebarNav";
import { SubNavBar } from "./components/SubNavBar";
import { SettingsModal } from "./components/SettingsModal";
import { UpdateCenterModal } from "./components/UpdateCenterModal";
import { APP_BRAND_NAME, PRIMARY_NAV_ITEMS } from "./config/navigation";
import { isWebOnlyMode } from "./utils/runtimeMode";
import type {
  ProjectCheckLaunchContext,
  WorkspaceStateSummary,
} from "./services/projects";
import {
  createUserWorkspace,
  deleteUserWorkspace,
  getUserStorageStatus,
  setArchiveEnabled,
  switchUserWorkspace,
} from "./services/projects";
import {
  getWebServerStatus,
  type WebServerStatus,
} from "./services/webServer";
import {
  applyRuleUpdates,
  checkAppUpdate,
  checkRuleUpdates,
  getSyncStatus,
  installAppUpdate,
  saveSyncPreferences,
  type AppUpdateCheckResult,
  type RuleUpdateCheckResult,
  type SyncStatusSummary,
} from "./services/sync";

export function App() {
  const webOnlyMode = isWebOnlyMode();
  const [activePrimaryId, setActivePrimaryId] = useState<string>(PRIMARY_NAV_ITEMS[0].id);
  const [activeSubByPrimary, setActiveSubByPrimary] = useState<Record<string, string>>(() => {
    const initial: Record<string, string> = {};
    for (const item of PRIMARY_NAV_ITEMS) {
      if (item.subItems && item.subItems.length > 0) {
        initial[item.id] = item.subItems[0].id;
      }
    }
    return initial;
  });
  const [collapsed, setCollapsed] = useState<boolean>(false);

  const [updateModalOpen, setUpdateModalOpen] = useState<boolean>(false);
  const [syncStatus, setSyncStatus] = useState<SyncStatusSummary | null>(null);
  const [ruleCheck, setRuleCheck] = useState<RuleUpdateCheckResult | null>(null);
  const [appCheck, setAppCheck] = useState<AppUpdateCheckResult | null>(null);
  const [checkingUpdates, setCheckingUpdates] = useState<boolean>(false);
  const [syncingRules, setSyncingRules] = useState<boolean>(false);
  const [installingApp, setInstallingApp] = useState<boolean>(false);
  const [savingPrefs, setSavingPrefs] = useState<boolean>(false);
  const [feedbackMsg, setFeedbackMsg] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [dataRevision, setDataRevision] = useState<number>(0);
  const [recordsRevision, setRecordsRevision] = useState<number>(0);
  const [selectedRecordProjectId, setSelectedRecordProjectId] = useState<string | null>(null);
  const [launchContext, setLaunchContext] = useState<ProjectCheckLaunchContext | null>(null);
  const [launchCounter, setLaunchCounter] = useState<number>(1);
  const [storageStatus, setStorageStatus] = useState<WorkspaceStateSummary | null>(null);
  const [settingsOpen, setSettingsOpen] = useState<boolean>(false);
  const [webStatus, setWebStatus] = useState<WebServerStatus | null>(null);

  const refreshStorageStatus = useCallback(async () => {
    try {
      const next = await getUserStorageStatus();
      setStorageStatus(next);
    } catch {
      // Desktop runtime storage query is optional in pure web preview
    }
  }, []);

  const runUpdateCheck = useCallback(async (allowAutoSync: boolean) => {
    setCheckingUpdates(true);
    setErrorMsg(null);
    try {
      const [status, rulesRes, appRes] = await Promise.all([
        getSyncStatus(),
        checkRuleUpdates(),
        checkAppUpdate(),
      ]);
      setSyncStatus(status);
      setRuleCheck(rulesRes);
      setAppCheck(appRes);

      if (allowAutoSync && status.auto_sync_rules && rulesRes.reachable && !rulesRes.up_to_date) {
        setSyncingRules(true);
        try {
          const applied = await applyRuleUpdates();
          setSyncStatus(applied.status);
          setRuleCheck({
            reachable: true,
            active_source: applied.active_source,
            offline_reason: null,
            checked_at: applied.synced_at,
            up_to_date: true,
            pending_regulations: [],
            catalog_update_available: false,
            remote_manifest_generated_at: rulesRes.remote_manifest_generated_at,
          });
          setDataRevision((n) => n + 1);
          setFeedbackMsg(
            `已自动同步 ${applied.applied_regulations.length} 部法规与 ${applied.catalog_rows_synced} 条词库记录`,
          );
        } finally {
          setSyncingRules(false);
        }
      }
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setCheckingUpdates(false);
    }
  }, []);

  useEffect(() => {
    if (webOnlyMode) {
      return;
    }
    void refreshStorageStatus();
    void getWebServerStatus()
      .then((next) => setWebStatus(next))
      .catch((err: unknown) => {
        setErrorMsg(err instanceof Error ? err.message : String(err));
      });
    const timer = window.setTimeout(() => {
      void runUpdateCheck(true);
    }, 350);
    return () => window.clearTimeout(timer);
  }, [webOnlyMode, refreshStorageStatus, runUpdateCheck]);

  const handleToggleArchiveEnabled = async (enabled: boolean) => {
    try {
      const next = await setArchiveEnabled(enabled);
      setStorageStatus(next);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    }
  };

  const resetForWorkspaceChange = (next: WorkspaceStateSummary) => {
    setStorageStatus(next);
    setSelectedRecordProjectId(null);
    setLaunchContext(null);
    setDataRevision((n) => n + 1);
    setRecordsRevision((n) => n + 1);
    void runUpdateCheck(true);
  };

  const handleCreateWorkspace = async (label: string) => {
    const next = await createUserWorkspace(label);
    resetForWorkspaceChange(next);
  };

  const handleSwitchWorkspace = async (workspaceId: string) => {
    const next = await switchUserWorkspace(workspaceId);
    resetForWorkspaceChange(next);
  };

  const handleDeleteWorkspace = async (workspaceId: string) => {
    const next = await deleteUserWorkspace(workspaceId);
    resetForWorkspaceChange(next);
  };

  const handleApplyRules = async () => {
    setSyncingRules(true);
    setErrorMsg(null);
    setFeedbackMsg(null);
    try {
      const applied = await applyRuleUpdates();
      setSyncStatus(applied.status);
      setRuleCheck((prev) => ({
        reachable: true,
        active_source: applied.active_source,
        offline_reason: null,
        checked_at: applied.synced_at,
        up_to_date: true,
        pending_regulations: [],
        catalog_update_available: false,
        remote_manifest_generated_at: prev?.remote_manifest_generated_at ?? null,
      }));
      setDataRevision((n) => n + 1);
      setFeedbackMsg("已同步最新法规与词典");
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSyncingRules(false);
    }
  };

  const handleInstallApp = async () => {
    setInstallingApp(true);
    setErrorMsg(null);
    setFeedbackMsg(null);
    try {
      await installAppUpdate();
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
      setInstallingApp(false);
    }
  };

  const handleSavePrefs = async (autoSync: boolean, customBaseUrl: string | null) => {
    setSavingPrefs(true);
    setErrorMsg(null);
    setFeedbackMsg(null);
    try {
      const updated = await saveSyncPreferences(autoSync, customBaseUrl);
      setSyncStatus(updated);
      setFeedbackMsg("已保存");
      void runUpdateCheck(false);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSavingPrefs(false);
    }
  };

  const activePrimary = PRIMARY_NAV_ITEMS.find((item) => item.id === activePrimaryId);
  const subItems = activePrimary?.subItems ?? [];
  const activeSubId = activeSubByPrimary[activePrimaryId] ?? subItems[0]?.id ?? "";
  const activeSub = subItems.find((sub) => sub.id === activeSubId);

  const pendingRuleCount =
    (ruleCheck?.pending_regulations.length ?? 0) + (ruleCheck?.catalog_update_available ? 1 : 0);
  const hasAppUpdate = Boolean(appCheck?.available);
  const hasAppOffline = Boolean(appCheck && !appCheck.available && appCheck.offline_reason);
  const hasUpdates = pendingRuleCount > 0 || hasAppUpdate;

  const statusLabel = checkingUpdates
    ? "检查更新…"
    : hasUpdates
      ? hasAppUpdate && appCheck?.latest_version
        ? `新版 v${appCheck.latest_version}`
        : `法规更新 (${pendingRuleCount})`
      : (ruleCheck && !ruleCheck.reachable) || hasAppOffline
        ? `v${syncStatus?.app_version ?? "1.0.14"}（离线）`
        : `v${syncStatus?.app_version ?? "1.0.14"}（已同步）`;

  const handleSelectSub = (subId: string) => {
    setActiveSubByPrimary((prev) => ({
      ...prev,
      [activePrimaryId]: subId,
    }));
  };

  if (webOnlyMode) {
    return (
      <div className="app-shell app-shell-web">
        <div className="workspace-column">
          <header className="web-topbar">
            <div className="web-brand-group">
              <BrandWordmark label={APP_BRAND_NAME} className="web-brand-svg" />
              <span className="web-mode-badge">合规筛查 Web 版</span>
            </div>
            <span className="web-mode-note">
              仅开放 CAS 录入识别、通用法律法规选择与合规报告核查导出（不留存配方记录）
            </span>
          </header>
          <main className="workspace-stage" data-route="compliance:cas-check" aria-label="CAS输入与核查报告">
            <CasCheckView readOnlyCatalog archiveEnabled={false} />
          </main>
        </div>
      </div>
    );
  }

  return (
    <div className="app-shell">
      <SidebarNav
        brandName={APP_BRAND_NAME}
        brandSlot={<BrandWordmark label={APP_BRAND_NAME} className="sidebar-brand-svg" />}
        items={PRIMARY_NAV_ITEMS}
        activeId={activePrimaryId}
        collapsed={collapsed}
        onSelect={setActivePrimaryId}
        onToggleCollapse={() => setCollapsed((prev) => !prev)}
      />
      <div className="workspace-column">
        <SubNavBar
          items={subItems}
          activeId={activeSubId}
          onSelect={handleSelectSub}
          rightSlot={
            <div className="topbar-right-actions">
              <button
                type="button"
                className="upd-trigger settings-trigger"
                data-running={webStatus?.running ? "true" : "false"}
                title="打开系统设置（Web 服务与通用配置）"
                onClick={() => setSettingsOpen(true)}
              >
                <Settings size={13} strokeWidth={1.75} aria-hidden="true" />
                <span>设置</span>
                {webStatus?.running && (
                  <span className="settings-live-dot" aria-label="Web 服务运行中" />
                )}
              </button>
              <button
                type="button"
                className="upd-trigger"
                data-has-update={hasUpdates ? "true" : "false"}
                title="查看软件版本与法规库在线更新"
                onClick={() => {
                  setFeedbackMsg(null);
                  setErrorMsg(null);
                  setUpdateModalOpen(true);
                }}
              >
                <RefreshCw
                  size={13}
                  strokeWidth={1.75}
                  className={checkingUpdates || syncingRules ? "upd-spin" : ""}
                  aria-hidden="true"
                />
                <span>{statusLabel}</span>
              </button>
            </div>
          }
        />
        <main
          className="workspace-stage"
          data-route={activeSubId ? `${activePrimaryId}:${activeSubId}` : activePrimaryId}
          aria-label={activeSub?.label ?? activePrimary?.label ?? ""}
        >
          {activePrimaryId === "compliance" && activeSubId === "cas-check" && (
            <CasCheckView
              key={`cas-${dataRevision}`}
              launchContext={launchContext}
              archiveEnabled={storageStatus?.archive_enabled ?? true}
              onToggleArchiveEnabled={handleToggleArchiveEnabled}
              workspaceLabel={storageStatus?.active_workspace_label}
              onClearLaunchContext={() => setLaunchContext(null)}
              onArchiveSuccess={(projectId) => {
                setSelectedRecordProjectId(projectId);
                setRecordsRevision((n) => n + 1);
                void refreshStorageStatus();
              }}
              onJumpToRecords={(projectId) => {
                setSelectedRecordProjectId(projectId);
                setRecordsRevision((n) => n + 1);
                handleSelectSub("records");
              }}
            />
          )}
          {activePrimaryId === "compliance" && activeSubId === "records" && (
            <ProjectRecordsView
              key={`rec-${recordsRevision}`}
              initialProjectId={selectedRecordProjectId}
              storageStatus={storageStatus}
              onToggleArchiveEnabled={handleToggleArchiveEnabled}
              onCreateWorkspace={handleCreateWorkspace}
              onSwitchWorkspace={handleSwitchWorkspace}
              onDeleteWorkspace={handleDeleteWorkspace}
              onClearedAll={() => {
                setSelectedRecordProjectId(null);
                setDataRevision((n) => n + 1);
                setRecordsRevision((n) => n + 1);
                void refreshStorageStatus();
              }}
              onLaunchModelCheck={(ctx) => {
                const nonce = launchCounter;
                setLaunchCounter((c) => c + 1);
                setSelectedRecordProjectId(ctx.projectId);
                setLaunchContext({ ...ctx, launchNonce: nonce });
                handleSelectSub("cas-check");
              }}
            />
          )}
          {activePrimaryId === "compliance" && activeSubId === "regulations" && (
            <RegulationLibraryView key={`reg-${dataRevision}`} />
          )}
          {activePrimaryId === "compliance" && activeSubId === "enterprise-docs" && (
            <EnterpriseDocsView
              key={`edoc-${recordsRevision}`}
              workspaceLabel={storageStatus?.active_workspace_label}
            />
          )}
          {activePrimaryId === "cas-lookup" && (
            <CasLookupView
              mode={activeSubId === "batch" ? "batch" : "single"}
              onSendToComplianceCheck={(rows) => {
                const nonce = launchCounter;
                setLaunchCounter((c) => c + 1);
                setLaunchContext({
                  projectId: "",
                  projectName: "",
                  customerName: null,
                  modelCode: "",
                  preferredRegIds: [],
                  initialRows: rows,
                  launchNonce: nonce,
                });
                setActivePrimaryId("compliance");
                setActiveSubByPrimary((prev) => ({
                  ...prev,
                  compliance: "cas-check",
                }));
              }}
            />
          )}
        </main>
      </div>
      <SettingsModal
        open={settingsOpen}
        webStatus={webStatus}
        onWebStatusChange={setWebStatus}
        onClose={() => setSettingsOpen(false)}
      />
      <UpdateCenterModal
        open={updateModalOpen}
        status={syncStatus}
        ruleCheck={ruleCheck}
        appCheck={appCheck}
        checking={checkingUpdates}
        syncingRules={syncingRules}
        installingApp={installingApp}
        savingPrefs={savingPrefs}
        feedbackMsg={feedbackMsg}
        errorMsg={errorMsg}
        onClose={() => setUpdateModalOpen(false)}
        onCheckAll={() => void runUpdateCheck(false)}
        onApplyRules={() => void handleApplyRules()}
        onInstallApp={() => void handleInstallApp()}
        onSavePreferences={(autoSync, customUrl) => void handleSavePrefs(autoSync, customUrl)}
      />
    </div>
  );
}

export default App;
