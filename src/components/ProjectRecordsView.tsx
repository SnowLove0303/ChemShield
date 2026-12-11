import { useCallback, useEffect, useMemo, useState } from "react";
import {
  ArrowLeft,
  FolderKanban,
  GitCompare,
  Pencil,
  Play,
  Plus,
  Search,
  Trash2,
  X,
} from "lucide-react";
import {
  clearAllProjectRecords,
  compareProjectEvaluations,
  createProjectRecord,
  deleteProjectEvaluation,
  deleteProjectRecord,
  getProjectDetailRecords,
  getProjectEvaluationDetail,
  listProjectRecords,
  updateProjectRecord,
  type EvaluationHistoryDetail,
  type ProjectCheckLaunchContext,
  type ProjectModelOverview,
  type ProjectRecordsDetail,
  type ProjectSummaryRecord,
  type SnapshotDiffResult,
  type StoredInputRow,
  type WorkspaceStateSummary,
} from "../services/projects";
import type { CasInputRow, ConcentrationUnit } from "../services/cas";
import { buildExportDocumentFromHistoryDetail } from "../utils/reportExportModel";
import { ReportExportControl } from "./ReportExportControl";

export interface ProjectRecordsViewProps {
  initialProjectId?: string | null;
  storageStatus?: WorkspaceStateSummary | null;
  onToggleArchiveEnabled?: (enabled: boolean) => Promise<void> | void;
  onCreateWorkspace?: (label: string) => Promise<void>;
  onSwitchWorkspace?: (workspaceId: string) => Promise<void>;
  onDeleteWorkspace?: (workspaceId: string) => Promise<void>;
  onClearedAll?: () => void;
  onLaunchModelCheck: (ctx: Omit<ProjectCheckLaunchContext, "launchNonce">) => void;
}

function toConcentrationUnit(unit: string): ConcentrationUnit {
  if (unit === "ppm" || unit === "mg/kg" || unit === "%") {
    return unit;
  }
  return "%";
}

function toCasInputRows(rows: StoredInputRow[] | undefined): CasInputRow[] | undefined {
  if (!rows || rows.length === 0) return undefined;
  return rows.map((row, idx) => ({
    row_id: row.row_id || `cas-row-${idx + 1}`,
    cas_no: row.cas_no,
    content_raw: row.content_raw,
    unit: toConcentrationUnit(row.unit),
    material_note: row.material_note,
  }));
}

function diffChangeLabel(kind: string): string {
  switch (kind) {
    case "RESOLVED":
      return "已消除";
    case "IMPROVED":
      return "风险降低";
    case "NEW_ISSUE":
      return "新增风险";
    case "WORSENED":
      return "风险升级";
    case "ADDED":
      return "新增法规";
    case "REMOVED":
      return "移除法规";
    case "VERDICT_CHANGED":
      return "结论变化";
    case "VERSION_CHANGED":
      return "版本升级";
    default:
      return "无变化";
  }
}

export function ProjectRecordsView({
  initialProjectId,
  storageStatus,
  onToggleArchiveEnabled,
  onCreateWorkspace,
  onSwitchWorkspace,
  onDeleteWorkspace,
  onClearedAll,
  onLaunchModelCheck,
}: ProjectRecordsViewProps) {
  const [projects, setProjects] = useState<ProjectSummaryRecord[]>([]);
  const [searchKeyword, setSearchKeyword] = useState<string>("");
  const [loadingList, setLoadingList] = useState<boolean>(true);
  const [selectedProjectId, setSelectedProjectId] = useState<string | null>(
    initialProjectId ?? null,
  );
  const [detail, setDetail] = useState<ProjectRecordsDetail | null>(null);
  const [loadingDetail, setLoadingDetail] = useState<boolean>(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const [newFormOpen, setNewFormOpen] = useState<boolean>(false);
  const [newName, setNewName] = useState<string>("");
  const [newCustomer, setNewCustomer] = useState<string>("");
  const [editingProjectId, setEditingProjectId] = useState<string | null>(null);
  const [editName, setEditName] = useState<string>("");
  const [editCustomer, setEditCustomer] = useState<string>("");
  const [confirmDeleteProjectId, setConfirmDeleteProjectId] = useState<string | null>(null);

  const [quickModelCode, setQuickModelCode] = useState<string>("");
  const [modelFilter, setModelFilter] = useState<string>("");
  const [confirmDeleteEvalId, setConfirmDeleteEvalId] = useState<string | null>(null);

  const [inspectedEval, setInspectedEval] = useState<EvaluationHistoryDetail | null>(null);
  const [compareIds, setCompareIds] = useState<string[]>([]);
  const [diffResult, setDiffResult] = useState<SnapshotDiffResult | null>(null);
  const [submitting, setSubmitting] = useState<boolean>(false);

  const [newWsOpen, setNewWsOpen] = useState<boolean>(false);
  const [newWsLabel, setNewWsLabel] = useState<string>("");
  const [confirmDeleteWsId, setConfirmDeleteWsId] = useState<string | null>(null);
  const [clearAllOpen, setClearAllOpen] = useState<boolean>(false);
  const [clearConfirmed, setClearConfirmed] = useState<boolean>(false);
  const [clearFeedback, setClearFeedback] = useState<string | null>(null);
  const [exportStatus, setExportStatus] = useState<string | null>(null);
  const [exportError, setExportError] = useState<string | null>(null);

  const refreshProjects = useCallback(
    async (preferSelectId?: string | null) => {
      setLoadingList(true);
      setErrorMsg(null);
      try {
        const list = await listProjectRecords(searchKeyword);
        setProjects(list);
        setSelectedProjectId((prev) => {
          const target = preferSelectId !== undefined ? preferSelectId : prev;
          if (target && list.some((p) => p.id === target)) {
            return target;
          }
          return list[0]?.id ?? null;
        });
      } catch (err: unknown) {
        setErrorMsg(err instanceof Error ? err.message : String(err));
      } finally {
        setLoadingList(false);
      }
    },
    [searchKeyword],
  );

  useEffect(() => {
    if (initialProjectId) {
      setSelectedProjectId(initialProjectId);
    }
  }, [initialProjectId]);

  useEffect(() => {
    void refreshProjects();
  }, [refreshProjects]);

  const loadDetail = useCallback(async (projectId: string | null) => {
    if (!projectId) {
      setDetail(null);
      return;
    }
    setLoadingDetail(true);
    setErrorMsg(null);
    try {
      const data = await getProjectDetailRecords(projectId);
      setDetail(data);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
      setDetail(null);
    } finally {
      setLoadingDetail(false);
    }
  }, []);

  useEffect(() => {
    setModelFilter("");
    setInspectedEval(null);
    setCompareIds([]);
    setDiffResult(null);
    void loadDetail(selectedProjectId);
  }, [selectedProjectId, loadDetail]);

  const handleCreateProject = async (event: React.FormEvent) => {
    event.preventDefault();
    if (!newName.trim() || submitting) return;
    setSubmitting(true);
    setErrorMsg(null);
    try {
      const created = await createProjectRecord(newName.trim(), newCustomer.trim() || null);
      setNewName("");
      setNewCustomer("");
      setNewFormOpen(false);
      await refreshProjects(created.id);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const handleSaveEditProject = async (projectId: string) => {
    if (!editName.trim() || submitting) return;
    setSubmitting(true);
    setErrorMsg(null);
    try {
      await updateProjectRecord(projectId, editName.trim(), editCustomer.trim() || null);
      setEditingProjectId(null);
      await refreshProjects(projectId);
      await loadDetail(projectId);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const handleDeleteProject = async (projectId: string) => {
    if (submitting) return;
    setSubmitting(true);
    setErrorMsg(null);
    try {
      await deleteProjectRecord(projectId);
      setConfirmDeleteProjectId(null);
      await refreshProjects(null);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const handleInspectEvaluation = async (evalId: string) => {
    setErrorMsg(null);
    setDiffResult(null);
    setExportStatus(null);
    setExportError(null);
    try {
      const res = await getProjectEvaluationDetail(evalId);
      setInspectedEval(res);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    }
  };

  const handleDeleteEvaluation = async (evalId: string) => {
    if (!selectedProjectId || submitting) return;
    setSubmitting(true);
    setErrorMsg(null);
    try {
      await deleteProjectEvaluation(evalId);
      setConfirmDeleteEvalId(null);
      if (inspectedEval?.id === evalId) {
        setInspectedEval(null);
      }
      setCompareIds((prev) => prev.filter((id) => id !== evalId));
      await refreshProjects(selectedProjectId);
      await loadDetail(selectedProjectId);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const handleToggleCompare = (evalId: string) => {
    setDiffResult(null);
    setCompareIds((prev) => {
      if (prev.includes(evalId)) {
        return prev.filter((id) => id !== evalId);
      }
      if (prev.length >= 2) {
        return [prev[1], evalId];
      }
      return [...prev, evalId];
    });
  };

  const handleRunCompare = async () => {
    if (compareIds.length !== 2 || !detail) return;
    setErrorMsg(null);
    setInspectedEval(null);
    const ordered = detail.history
      .filter((h) => compareIds.includes(h.id))
      .slice()
      .reverse();
    const olderId = ordered[0]?.id ?? compareIds[1];
    const newerId = ordered[1]?.id ?? compareIds[0];
    try {
      const diff = await compareProjectEvaluations(olderId, newerId);
      setDiffResult(diff);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    }
  };

  const handleLaunchForModel = (
    modelCode: string,
    regIds: string[],
    initialRows?: CasInputRow[],
  ) => {
    if (!detail) return;
    const cleanModel = modelCode.trim();
    if (!cleanModel) return;
    onLaunchModelCheck({
      projectId: detail.project.id,
      projectName: detail.project.name,
      customerName: detail.project.customer_name,
      modelCode: cleanModel,
      preferredRegIds: regIds,
      initialRows,
    });
  };

  const handleSubmitNewWorkspace = async (event: React.FormEvent) => {
    event.preventDefault();
    const clean = newWsLabel.trim();
    if (!clean || !onCreateWorkspace || submitting) return;
    setSubmitting(true);
    setErrorMsg(null);
    setClearFeedback(null);
    try {
      await onCreateWorkspace(clean);
      setNewWsLabel("");
      setNewWsOpen(false);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const handleConfirmSwitchWorkspace = async (workspaceId: string) => {
    if (!onSwitchWorkspace || submitting) return;
    setSubmitting(true);
    setErrorMsg(null);
    setClearFeedback(null);
    setConfirmDeleteWsId(null);
    try {
      await onSwitchWorkspace(workspaceId);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const handleConfirmDeleteWorkspace = async (workspaceId: string) => {
    if (!onDeleteWorkspace || submitting) return;
    setSubmitting(true);
    setErrorMsg(null);
    try {
      await onDeleteWorkspace(workspaceId);
      setConfirmDeleteWsId(null);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const handleConfirmClearAll = async (event: React.FormEvent) => {
    event.preventDefault();
    if (!clearConfirmed || submitting) return;
    setSubmitting(true);
    setErrorMsg(null);
    try {
      const res = await clearAllProjectRecords();
      setClearAllOpen(false);
      setClearConfirmed(false);
      setDetail(null);
      setInspectedEval(null);
      setDiffResult(null);
      setSelectedProjectId(null);
      setProjects([]);
      setClearFeedback(
        `已彻底清空 ${res.deleted_projects} 个项目与 ${res.deleted_evaluations} 条检测记录并回收空间`,
      );
      onClearedAll?.();
      await refreshProjects(null);
    } catch (err: unknown) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const filteredHistory = useMemo(() => {
    if (!detail) return [];
    if (!modelFilter) return detail.history;
    return detail.history.filter((item) => item.model_code === modelFilter);
  }, [detail, modelFilter]);

  const handleLaunchNewQuickModel = (event: React.FormEvent) => {
    event.preventDefault();
    if (!detail || !quickModelCode.trim()) return;
    handleLaunchForModel(quickModelCode, []);
    setQuickModelCode("");
  };

  const activeWorkspace =
    storageStatus?.workspaces.find((w) => w.id === storageStatus.active_workspace_id) ?? null;

  return (
    <div className="prj-page">
      <div className="prj-storage-strip" aria-label="本地数据隔离与留档控制">
        <div className="prj-ws-controls">
          <label className="cas-bind-label">
            <span>个人数据工作区</span>
            <select
              className="reg-select-control"
              value={storageStatus?.active_workspace_id ?? "default"}
              disabled={!storageStatus || submitting}
              onChange={(e) => void handleConfirmSwitchWorkspace(e.target.value)}
            >
              {(storageStatus?.workspaces ?? []).length === 0 ? (
                <option value="default">
                  {storageStatus?.active_workspace_label ?? "当前系统默认私有库"}
                </option>
              ) : (
                storageStatus?.workspaces.map((ws) => (
                  <option key={ws.id} value={ws.id}>
                    {ws.label}（{ws.project_count} 项目 / {ws.evaluation_count} 记录）
                  </option>
                ))
              )}
            </select>
          </label>

          {newWsOpen ? (
            <form className="cas-bind-quick" onSubmit={(e) => void handleSubmitNewWorkspace(e)}>
              <input
                type="text"
                className="prj-input cas-bind-model-input"
                value={newWsLabel}
                onChange={(e) => setNewWsLabel(e.target.value)}
                placeholder="输入使用人或独立库名称"
                aria-label="新建隔离工作区名称"
              />
              <button
                type="submit"
                className="cas-mini-btn"
                disabled={!newWsLabel.trim() || submitting}
              >
                创建
              </button>
              <button
                type="button"
                className="cas-mini-btn"
                onClick={() => {
                  setNewWsOpen(false);
                  setNewWsLabel("");
                }}
              >
                取消
              </button>
            </form>
          ) : (
            <button
              type="button"
              className="cas-mini-btn"
              disabled={!onCreateWorkspace || submitting}
              onClick={() => setNewWsOpen(true)}
            >
              + 新建隔离库
            </button>
          )}

          {activeWorkspace && !activeWorkspace.is_default && (
            confirmDeleteWsId === activeWorkspace.id ? (
              <span className="cas-bind-quick">
                <button
                  type="button"
                  className="prj-danger-btn"
                  disabled={submitting}
                  onClick={() => void handleConfirmDeleteWorkspace(activeWorkspace.id)}
                >
                  确认移除此工作区
                </button>
                <button
                  type="button"
                  className="cas-mini-btn"
                  onClick={() => setConfirmDeleteWsId(null)}
                >
                  取消
                </button>
              </span>
            ) : (
              <button
                type="button"
                className="cas-mini-btn"
                onClick={() => setConfirmDeleteWsId(activeWorkspace.id)}
              >
                移除当前工作区
              </button>
            )
          )}
        </div>

        <div className="prj-ws-controls">
          <label className="cas-archive-toggle">
            <input
              type="checkbox"
              checked={storageStatus?.archive_enabled ?? true}
              disabled={submitting}
              onChange={(e) => void onToggleArchiveEnabled?.(e.target.checked)}
            />
            <span>检测后留档记录</span>
          </label>
          <button
            type="button"
            className="prj-danger-btn"
            disabled={submitting}
            onClick={() => {
              setClearConfirmed(false);
              setClearAllOpen(true);
            }}
          >
            彻底清空记录
          </button>
        </div>
      </div>

      {clearFeedback && (
        <div className="prj-sanitized-banner" role="status">
          {clearFeedback}
        </div>
      )}

      <section className="prj-layout" aria-label="项目记录与检测历史">
      <aside className="prj-sidebar" aria-label="项目列表">
        <div className="prj-sidebar-head">
          <label className="reg-search-box prj-search">
            <Search size={14} className="reg-search-icon" strokeWidth={1.75} aria-hidden="true" />
            <input
              type="search"
              className="reg-search-input"
              value={searchKeyword}
              onChange={(e) => setSearchKeyword(e.target.value)}
              placeholder="搜索项目或客户"
              aria-label="搜索项目"
            />
            {searchKeyword && (
              <button
                type="button"
                className="reg-search-clear"
                aria-label="清空项目搜索"
                onClick={() => setSearchKeyword("")}
              >
                <X size={13} strokeWidth={1.75} aria-hidden="true" />
              </button>
            )}
          </label>
          <button
            type="button"
            className="cas-primary-btn"
            onClick={() => setNewFormOpen((prev) => !prev)}
          >
            <Plus size={14} strokeWidth={1.75} aria-hidden="true" />
            <span>新建</span>
          </button>
        </div>

        {newFormOpen && (
          <form className="prj-inline-form" onSubmit={(e) => void handleCreateProject(e)}>
            <input
              type="text"
              className="prj-input"
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              placeholder="项目名称（必填）"
              aria-label="新建项目名称"
              required
            />
            <input
              type="text"
              className="prj-input"
              value={newCustomer}
              onChange={(e) => setNewCustomer(e.target.value)}
              placeholder="客户名称（选填）"
              aria-label="客户名称"
            />
            <div className="prj-form-actions">
              <button
                type="button"
                className="cas-mini-btn"
                onClick={() => setNewFormOpen(false)}
              >
                取消
              </button>
              <button
                type="submit"
                className="cas-primary-btn"
                disabled={!newName.trim() || submitting}
              >
                保存
              </button>
            </div>
          </form>
        )}

        <div className="prj-list">
          {loadingList && projects.length === 0 ? (
            <div className="prj-empty-side">正在加载项目…</div>
          ) : projects.length === 0 ? (
            <div className="prj-empty-side">暂无项目记录</div>
          ) : (
            projects.map((proj) => {
              const active = proj.id === selectedProjectId;
              const isEditing = editingProjectId === proj.id;
              const isConfirmDelete = confirmDeleteProjectId === proj.id;

              if (isEditing) {
                return (
                  <div key={proj.id} className="prj-item-row prj-item-row-edit">
                    <input
                      type="text"
                      className="prj-input"
                      value={editName}
                      onChange={(e) => setEditName(e.target.value)}
                      aria-label="修改项目名称"
                    />
                    <input
                      type="text"
                      className="prj-input"
                      value={editCustomer}
                      onChange={(e) => setEditCustomer(e.target.value)}
                      placeholder="客户名称"
                      aria-label="修改客户名称"
                    />
                    <div className="prj-form-actions">
                      <button
                        type="button"
                        className="cas-mini-btn"
                        onClick={() => setEditingProjectId(null)}
                      >
                        取消
                      </button>
                      <button
                        type="button"
                        className="cas-primary-btn"
                        disabled={!editName.trim() || submitting}
                        onClick={() => void handleSaveEditProject(proj.id)}
                      >
                        保存
                      </button>
                    </div>
                  </div>
                );
              }

              return (
                <div
                  key={proj.id}
                  className="prj-item-row"
                  data-active={active ? "true" : "false"}
                >
                  <button
                    type="button"
                    className="prj-list-select"
                    onClick={() => setSelectedProjectId(proj.id)}
                  >
                    <div className="prj-list-title-row">
                      <span className="prj-list-name">{proj.name}</span>
                      {proj.customer_name && (
                        <span className="prj-list-customer">{proj.customer_name}</span>
                      )}
                    </div>
                    <div className="prj-list-meta">
                      <span>{proj.model_count} 型号</span>
                      <span>{proj.evaluation_count} 次检测</span>
                      {proj.latest_evaluated_at && <span>{proj.latest_evaluated_at.slice(0, 10)}</span>}
                    </div>
                  </button>
                  <div className="prj-list-ops">
                    {isConfirmDelete ? (
                      <>
                        <button
                          type="button"
                          className="prj-danger-btn"
                          disabled={submitting}
                          onClick={() => void handleDeleteProject(proj.id)}
                        >
                          确认删除
                        </button>
                        <button
                          type="button"
                          className="cas-mini-btn"
                          onClick={() => setConfirmDeleteProjectId(null)}
                        >
                          取消
                        </button>
                      </>
                    ) : (
                      <>
                        <button
                          type="button"
                          className="prj-icon-btn"
                          aria-label={`编辑 ${proj.name}`}
                          title="编辑项目"
                          onClick={() => {
                            setEditingProjectId(proj.id);
                            setEditName(proj.name);
                            setEditCustomer(proj.customer_name ?? "");
                          }}
                        >
                          <Pencil size={13} strokeWidth={1.75} aria-hidden="true" />
                        </button>
                        <button
                          type="button"
                          className="prj-icon-btn"
                          aria-label={`删除 ${proj.name}`}
                          title="删除项目及关联历史"
                          onClick={() => setConfirmDeleteProjectId(proj.id)}
                        >
                          <Trash2 size={13} strokeWidth={1.75} aria-hidden="true" />
                        </button>
                      </>
                    )}
                  </div>
                </div>
              );
            })
          )}
        </div>
      </aside>

      <div className="prj-main">
        {errorMsg && (
          <div className="cas-error-notice" role="alert">
            {errorMsg}
          </div>
        )}

        {!selectedProjectId || (!loadingDetail && !detail) ? (
          <div className="prj-empty-main">
            <FolderKanban size={28} strokeWidth={1.5} aria-hidden="true" />
            <span>请选择或新建左侧项目以管理配方检测与历史</span>
          </div>
        ) : inspectedEval ? (
          <div className="prj-detail-pane">
            <div className="prj-subbar">
              <button
                type="button"
                className="cas-secondary-btn"
                onClick={() => setInspectedEval(null)}
              >
                <ArrowLeft size={14} strokeWidth={1.75} aria-hidden="true" />
                <span>返回历史列表</span>
              </button>
              <div className="prj-subbar-meta">
                <strong>{inspectedEval.snapshot.project_name}</strong>
                <span>型号：{inspectedEval.model_code}</span>
                <span>时间：{inspectedEval.evaluated_at}</span>
                <span
                  className="prj-verdict-pill"
                  data-verdict={inspectedEval.snapshot.summary.overall_verdict}
                >
                  {inspectedEval.snapshot.summary.verdict_label}
                </span>
              </div>
              <button
                type="button"
                className="cas-primary-btn"
                onClick={() =>
                  handleLaunchForModel(
                    inspectedEval.model_code,
                    inspectedEval.snapshot.regulations.map((r) => r.regulation_id),
                    toCasInputRows(inspectedEval.snapshot.input_rows),
                  )
                }
              >
                <Play size={13} strokeWidth={1.75} aria-hidden="true" />
                <span>
                  {inspectedEval.snapshot.input_rows && inspectedEval.snapshot.input_rows.length > 0
                    ? "载入本次物质重测"
                    : "带此型号重测"}
                </span>
              </button>
              <ReportExportControl
                buildDocument={(scope) =>
                  buildExportDocumentFromHistoryDetail(inspectedEval, scope)
                }
                onExportSuccess={(msg) => {
                  setExportError(null);
                  setExportStatus(msg);
                }}
                onExportError={(msg) => {
                  setExportStatus(null);
                  setExportError(msg);
                }}
              />
            </div>

            {exportError && (
              <div className="cas-error-notice" role="alert">
                {exportError}
              </div>
            )}

            {exportStatus && (
              <div className="cas-paste-notice" role="status">
                <span>{exportStatus}</span>
                <button
                  type="button"
                  className="cas-mini-btn"
                  onClick={() => setExportStatus(null)}
                >
                  关闭
                </button>
              </div>
            )}

            <div className="prj-sanitized-banner">
              {inspectedEval.snapshot.sanitized
                ? "脱敏历史快照（仅留存法规结论与命中依据，未存储原始配方含量配比）"
                : "完整留档快照（保留输入 CAS、含量数值及完整判定依据，仅存于当前隔离工作区本地库）"}
            </div>

            <div className="prj-reg-strip-list">
              {inspectedEval.snapshot.regulations.map((reg) => (
                <div key={reg.regulation_code} className="prj-reg-strip">
                  <div className="prj-reg-strip-title">
                    <strong>{reg.regulation_name_zh}</strong>
                    <span className="prj-reg-ver">{reg.version}</span>
                  </div>
                  <div className="prj-reg-strip-counts">
                    <span data-tone={reg.summary.fail_count > 0 ? "fail" : "muted"}>
                      超标 {reg.summary.fail_count}
                    </span>
                    <span data-tone={(reg.summary.warn_count ?? 0) > 0 ? "warn" : "muted"}>
                      警示 {reg.summary.warn_count ?? 0}
                    </span>
                    <span
                      data-tone={
                        reg.summary.review_count +
                          reg.summary.risk_count +
                          reg.summary.not_whitelisted_count +
                          (reg.summary.missing_cas_count ?? 0) >
                        0
                          ? "warn"
                          : "muted"
                      }
                    >
                      待核/条件{" "}
                      {reg.summary.review_count +
                        reg.summary.risk_count +
                        reg.summary.not_whitelisted_count +
                        (reg.summary.missing_cas_count ?? 0)}
                    </span>
                  </div>
                </div>
              ))}
            </div>

            {inspectedEval.snapshot.group_warnings.length > 0 && (
              <div className="rpt-warnings-box">
                <div className="rpt-warnings-head">
                  <strong>同组 / 重复汇总提示</strong>
                </div>
                <ul className="rpt-warnings-list">
                  {inspectedEval.snapshot.group_warnings.map((gw) => (
                    <li
                      key={`${gw.regulation_code}-${gw.aggregation_key}`}
                      className="rpt-warning-row"
                      data-outcome={gw.outcome}
                    >
                      <div className="rpt-warning-text">
                        {gw.regulation_name_zh}：{gw.label}（CAS：{gw.cas_list.join("、")}，限值{" "}
                        {gw.limit_display}，结论：{gw.outcome_label}）
                      </div>
                    </li>
                  ))}
                </ul>
              </div>
            )}

            <div className="prj-table-wrap">
              <table className="prj-table">
                <thead>
                  <tr>
                    <th className="prj-col-cas">CAS 号</th>
                    <th className="prj-col-name">物质名称</th>
                    {!inspectedEval.snapshot.sanitized && (
                      <th className="prj-col-input">输入含量</th>
                    )}
                    <th className="prj-col-worst">综合状态</th>
                    <th>各法规核查判定详情</th>
                  </tr>
                </thead>
                <tbody>
                  {inspectedEval.snapshot.items.map((item) => (
                    <tr key={`${item.row_number}-${item.cas_no}`}>
                      <td className="prj-col-cas cas-mono">{item.cas_no}</td>
                      <td className="prj-col-name">
                        <div>{item.substance_name_zh ?? "—"}</div>
                        {item.material_note && (
                          <div className="prj-subnote">{item.material_note}</div>
                        )}
                      </td>
                      {!inspectedEval.snapshot.sanitized && (
                        <td className="prj-col-input cas-mono">
                          <div>{item.input_display ?? "定性核查"}</div>
                          {item.converted_ppm_display && (
                            <div className="prj-subnote">折算 {item.converted_ppm_display}</div>
                          )}
                        </td>
                      )}
                      <td className="prj-col-worst">
                        <span className="rpt-outcome-text" data-outcome={item.worst_outcome}>
                          {item.worst_outcome_label}
                        </span>
                      </td>
                      <td>
                        <div className="prj-verdict-stack">
                          {item.verdicts.map((v) => (
                            <div
                              key={`${item.cas_no}-${v.regulation_code}`}
                              className="prj-verdict-line"
                              data-outcome={v.outcome}
                            >
                              <strong>{v.regulation_name_zh}</strong>
                              <span>：{v.outcome_label}</span>
                              {v.primary_group_name && <span>（{v.primary_group_name}）</span>}
                              {v.limit_display !== "—" && <span>（限值：{v.limit_display}）</span>}
                              {v.matched_rules.length > 1 && (
                                <span>，共命中 {v.matched_rules.length} 组条款</span>
                              )}
                              {!inspectedEval.snapshot.sanitized && v.explanation && (
                                <div className="prj-verdict-explain">{v.explanation}</div>
                              )}
                            </div>
                          ))}
                        </div>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        ) : diffResult ? (
          <div className="prj-detail-pane">
            <div className="prj-subbar">
              <button
                type="button"
                className="cas-secondary-btn"
                onClick={() => setDiffResult(null)}
              >
                <ArrowLeft size={14} strokeWidth={1.75} aria-hidden="true" />
                <span>返回历史列表</span>
              </button>
              <div className="prj-subbar-meta">
                <strong>结论变化对比</strong>
                <span>
                  {diffResult.older_model_code} ({diffResult.older_evaluated_at}) →{" "}
                  {diffResult.newer_model_code} ({diffResult.newer_evaluated_at})
                </span>
                <span className="prj-verdict-pill" data-verdict={diffResult.older_verdict}>
                  {diffResult.older_verdict_label}
                </span>
                <span>→</span>
                <span className="prj-verdict-pill" data-verdict={diffResult.newer_verdict}>
                  {diffResult.newer_verdict_label}
                </span>
              </div>
            </div>

            <div className="prj-section-block">
              <h3 className="prj-block-title">法规覆盖与结论变化</h3>
              <div className="prj-table-wrap">
                <table className="prj-table">
                  <thead>
                    <tr>
                      <th>法律法规</th>
                      <th>状态变化</th>
                      <th>旧版 / 新版</th>
                      <th>超标数变化</th>
                      <th>警示数变化</th>
                    </tr>
                  </thead>
                  <tbody>
                    {diffResult.regulation_changes.map((rc) => (
                      <tr key={rc.regulation_code}>
                        <td>{rc.regulation_name_zh}</td>
                        <td>{diffChangeLabel(rc.change_kind)}</td>
                        <td className="prj-subnote">
                          {(rc.older_version ?? "—") + " → " + (rc.newer_version ?? "—")}
                        </td>
                        <td>
                          {rc.older_fail_count} → {rc.newer_fail_count}
                        </td>
                        <td>
                          {rc.older_warn_count} → {rc.newer_warn_count}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>

            <div className="prj-section-block">
              <h3 className="prj-block-title">受控物质判定变化</h3>
              {diffResult.finding_changes.length === 0 ? (
                <div className="prj-empty-inline">两次记录的受控物质命中结论一致</div>
              ) : (
                <div className="prj-table-wrap">
                  <table className="prj-table">
                    <thead>
                      <tr>
                        <th>CAS 号</th>
                        <th>物质名称</th>
                        <th>所属法规</th>
                        <th>变化类型</th>
                        <th>原结论</th>
                        <th>新结论</th>
                      </tr>
                    </thead>
                    <tbody>
                      {diffResult.finding_changes.map((fc) => (
                        <tr key={`${fc.cas_no}-${fc.regulation_code}`}>
                          <td className="cas-mono">{fc.cas_no}</td>
                          <td>{fc.substance_name_zh ?? "—"}</td>
                          <td>{fc.regulation_name_zh}</td>
                          <td>{diffChangeLabel(fc.change_kind)}</td>
                          <td>{fc.older_outcome_label ?? "未检"}</td>
                          <td>{fc.newer_outcome_label ?? "未检"}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          </div>
        ) : loadingDetail || !detail ? (
          <div className="prj-empty-main">正在读取项目历史…</div>
        ) : (
          <div className="prj-detail-pane">
            <div className="prj-project-header">
              <div className="prj-project-title-col">
                <h2 className="prj-project-title">{detail.project.name}</h2>
                <div className="prj-project-sub">
                  {detail.project.customer_name && <span>客户：{detail.project.customer_name}</span>}
                  <span>型号 {detail.models.length} 个</span>
                  <span>检测历史 {detail.history.length} 条</span>
                </div>
              </div>

              <form className="prj-quick-launch" onSubmit={handleLaunchNewQuickModel}>
                <input
                  type="text"
                  className="prj-input prj-quick-input"
                  value={quickModelCode}
                  onChange={(e) => setQuickModelCode(e.target.value)}
                  placeholder="输入新配方 / 型号编号"
                  aria-label="新配方型号编号"
                />
                <button
                  type="submit"
                  className="cas-primary-btn"
                  disabled={!quickModelCode.trim()}
                >
                  <Play size={13} strokeWidth={1.75} aria-hidden="true" />
                  <span>发起新检测</span>
                </button>
              </form>
            </div>

            <div className="prj-section-block">
              <div className="prj-block-head">
                <h3 className="prj-block-title">配方 / 型号概览</h3>
                {modelFilter && (
                  <button
                    type="button"
                    className="cas-mini-btn"
                    onClick={() => setModelFilter("")}
                  >
                    显示全部型号历史
                  </button>
                )}
              </div>

              {detail.models.length === 0 ? (
                <div className="prj-empty-inline">
                  该项目暂无已归档型号；可在上方输入配方/型号编号发起首次检测
                </div>
              ) : (
                <div className="prj-model-grid">
                  {detail.models.map((m: ProjectModelOverview) => {
                    const selected = modelFilter === m.model_code;
                    return (
                      <div
                        key={m.model_code}
                        className="prj-model-tile"
                        data-selected={selected ? "true" : "false"}
                      >
                        <div className="prj-model-top">
                          <button
                            type="button"
                            className="prj-model-name-btn"
                            onClick={() =>
                              setModelFilter((prev) =>
                                prev === m.model_code ? "" : m.model_code,
                              )
                            }
                          >
                            {m.model_code}
                          </button>
                          <span
                            className="prj-verdict-pill"
                            data-verdict={m.latest_overall_verdict ?? "QUALITATIVE_ONLY"}
                          >
                            {m.latest_verdict_label}
                          </span>
                        </div>
                        <div className="prj-model-stats">
                          <span>共 {m.evaluation_count} 次检测</span>
                          <span>CAS {m.latest_cas_count} 项</span>
                          {m.latest_fail_count > 0 && (
                            <span className="prj-text-fail">超标 {m.latest_fail_count}</span>
                          )}
                          {m.latest_warn_count > 0 && (
                            <span className="prj-text-warn">警示 {m.latest_warn_count}</span>
                          )}
                        </div>
                        <div className="prj-model-foot">
                          <span className="prj-subnote">{m.latest_evaluated_at}</span>
                          <button
                            type="button"
                            className="cas-mini-btn"
                            onClick={() =>
                              handleLaunchForModel(m.model_code, m.latest_regulation_ids)
                            }
                          >
                            <Play size={12} strokeWidth={1.75} aria-hidden="true" />
                            <span>再次检测</span>
                          </button>
                        </div>
                      </div>
                    );
                  })}
                </div>
              )}
            </div>

            <div className="prj-section-block">
              <div className="prj-block-head">
                <h3 className="prj-block-title">
                  检测历史记录{modelFilter ? `（型号：${modelFilter}）` : ""}
                </h3>
                {detail.history.length >= 2 && (
                  <button
                    type="button"
                    className="cas-secondary-btn"
                    disabled={compareIds.length !== 2}
                    onClick={() => void handleRunCompare()}
                  >
                    <GitCompare size={13} strokeWidth={1.75} aria-hidden="true" />
                    <span>对比所选 ({compareIds.length}/2)</span>
                  </button>
                )}
              </div>

              {filteredHistory.length === 0 ? (
                <div className="prj-empty-inline">暂无检测历史快照</div>
              ) : (
                <div className="prj-table-wrap">
                  <table className="prj-table">
                    <thead>
                      <tr>
                        <th className="prj-col-cmp">对比</th>
                        <th className="prj-col-time">检测时间</th>
                        <th className="prj-col-model">配方 / 型号</th>
                        <th className="prj-col-verdict">总体结论</th>
                        <th className="prj-col-counts">风险统计</th>
                        <th>比对法规</th>
                        <th className="prj-col-ops">操作</th>
                      </tr>
                    </thead>
                    <tbody>
                      {filteredHistory.map((item) => {
                        const checked = compareIds.includes(item.id);
                        const confirmDel = confirmDeleteEvalId === item.id;
                        return (
                          <tr key={item.id}>
                            <td className="prj-col-cmp">
                              <input
                                type="checkbox"
                                checked={checked}
                                onChange={() => handleToggleCompare(item.id)}
                                aria-label={`选择 ${item.model_code} ${item.evaluated_at} 用于对比`}
                              />
                            </td>
                            <td className="cas-mono prj-col-time">{item.evaluated_at}</td>
                            <td className="prj-bold prj-col-model">{item.model_code}</td>
                            <td className="prj-col-verdict">
                              <span
                                className="prj-verdict-pill"
                                data-verdict={item.overall_verdict ?? "QUALITATIVE_ONLY"}
                              >
                                {item.verdict_label}
                              </span>
                            </td>
                            <td className="prj-col-counts">
                              <div className="prj-history-counts">
                                <span>{item.cas_count} CAS</span>
                                {item.fail_count > 0 && (
                                  <span className="prj-text-fail">超标 {item.fail_count}</span>
                                )}
                                {item.warn_count > 0 && (
                                  <span className="prj-text-warn">警示 {item.warn_count}</span>
                                )}
                                {item.review_count > 0 && (
                                  <span className="prj-text-warn">核实 {item.review_count}</span>
                                )}
                              </div>
                            </td>
                            <td
                              className="prj-subnote prj-col-regs"
                              title={
                                item.regulation_names.length > 0
                                  ? item.regulation_names.join("、")
                                  : undefined
                              }
                            >
                              <div className="prj-history-regs">
                                {item.regulation_names.length > 2
                                  ? `共 ${item.regulation_count} 部法规（${item.regulation_names.slice(0, 2).join("、")} 等）`
                                  : item.regulation_names.length > 0
                                    ? item.regulation_names.join("、")
                                    : `${item.regulation_count} 部法规`}
                              </div>
                            </td>
                            <td className="prj-col-ops">
                              <div className="prj-row-ops">
                                <button
                                  type="button"
                                  className="cas-mini-btn"
                                  onClick={() => void handleInspectEvaluation(item.id)}
                                >
                                  详情
                                </button>
                                {confirmDel ? (
                                  <>
                                    <button
                                      type="button"
                                      className="prj-danger-btn"
                                      disabled={submitting}
                                      onClick={() => void handleDeleteEvaluation(item.id)}
                                    >
                                      删除
                                    </button>
                                    <button
                                      type="button"
                                      className="cas-mini-btn"
                                      onClick={() => setConfirmDeleteEvalId(null)}
                                    >
                                      取消
                                    </button>
                                  </>
                                ) : (
                                  <button
                                    type="button"
                                    className="prj-icon-btn"
                                    aria-label={`删除 ${item.evaluated_at} 记录`}
                                    onClick={() => setConfirmDeleteEvalId(item.id)}
                                  >
                                    <Trash2 size={13} strokeWidth={1.75} aria-hidden="true" />
                                  </button>
                                )}
                              </div>
                            </td>
                          </tr>
                        );
                      })}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          </div>
        )}
      </div>
      </section>

      {clearAllOpen && (
        <div
          className="cas-modal-backdrop"
          role="presentation"
          onClick={(e) => {
            if (e.target === e.currentTarget && !submitting) {
              setClearAllOpen(false);
            }
          }}
        >
          <form
            className="cas-modal-dialog prj-modal-dialog"
            role="dialog"
            aria-modal="true"
            aria-labelledby="prj-clear-all-title"
            onSubmit={(e) => void handleConfirmClearAll(e)}
          >
            <div className="cas-modal-header">
              <h2 id="prj-clear-all-title" className="cas-section-title">
                彻底清空项目与检测记录
              </h2>
              <button
                type="button"
                className="cas-modal-close"
                aria-label="关闭清空确认窗口"
                disabled={submitting}
                onClick={() => setClearAllOpen(false)}
              >
                <X size={16} strokeWidth={1.75} aria-hidden="true" />
              </button>
            </div>
            <div className="prj-modal-body">
              <div className="prj-clear-confirm-box">
                将删除当前工作区（{storageStatus?.active_workspace_label ?? "默认库"}）中的全部项目与检测记录并执行
                SQLite VACUUM 回收磁盘空闲页。已导入的法律法规与 CAS 物质词典保留不受影响。
              </div>
              <label className="cas-archive-toggle">
                <input
                  type="checkbox"
                  checked={clearConfirmed}
                  disabled={submitting}
                  onChange={(e) => setClearConfirmed(e.target.checked)}
                />
                <span>我已确认：清空后当前工作区的项目与检测记录不可恢复</span>
              </label>
            </div>
            <div className="cas-modal-footer cas-modal-footer-end">
              <div className="cas-modal-footer-actions">
                <button
                  type="button"
                  className="cas-secondary-btn"
                  disabled={submitting}
                  onClick={() => setClearAllOpen(false)}
                >
                  取消
                </button>
                <button
                  type="submit"
                  className="prj-danger-btn"
                  disabled={!clearConfirmed || submitting}
                >
                  {submitting ? "正在清空…" : "确认彻底清空"}
                </button>
              </div>
            </div>
          </form>
        </div>
      )}
    </div>
  );
}
