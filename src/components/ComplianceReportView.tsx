import { useMemo, useState } from "react";
import { Archive, ArrowLeft, Check, ChevronDown, SlidersHorizontal, X } from "lucide-react";
import type { CasInputRow, CasNameMetadata } from "../services/cas";
import {
  archiveProjectEvaluation,
  createProjectRecord,
  type ProjectSummaryRecord,
} from "../services/projects";
import type { ComplianceCheckItem, ComplianceReport } from "../services/report";
import { buildExportDocumentFromLiveReport } from "../utils/reportExportModel";
import {
  formatControlOrMode,
  formatDisplayLimit,
  formatOutcomeHeadline,
  isControlledOutcome,
  isIssueOutcome,
  shouldShowSeparateScope,
} from "../utils/complianceDisplay";
import { ReportExportControl } from "./ReportExportControl";
import {
  SubstanceNameCell,
  buildSubstanceTooltip,
  parseDistinctAliases,
} from "./SubstanceNameCell";
import { isWebOnlyMode } from "../utils/runtimeMode";

export interface ReportProjectBinding {
  projectId: string;
  projectName: string;
  customerName?: string | null;
  modelCode: string;
}

export interface ComplianceReportViewProps {
  report: ComplianceReport;
  rawRows?: CasInputRow[];
  projectBinding?: ReportProjectBinding | null;
  availableProjects?: ProjectSummaryRecord[];
  archiveEnabled?: boolean;
  webMode?: boolean;
  onToggleArchiveEnabled?: (enabled: boolean) => Promise<void> | void;
  initialArchivedInfo?: { projectId: string; modelCode: string } | null;
  initialArchiveError?: string | null;
  onProjectsChanged?: () => void;
  onArchived?: (projectId: string, modelCode: string) => void;
  onJumpToRecords?: (projectId: string) => void;
  onBackToInput: () => void;
  onReselectRegulations: () => void;
  onCatalogUpdated: (casNo: string, meta: CasNameMetadata) => void;
}

type ReportFilterMode = "all" | "issues" | "controlled";
type ReportGroupMode = "by-regulation" | "by-cas";

function matchesFilter(item: ComplianceCheckItem, filterMode: ReportFilterMode): boolean {
  if (filterMode === "all") return true;
  if (filterMode === "issues") return isIssueOutcome(item.outcome);
  return isControlledOutcome(item.outcome);
}

export function ComplianceReportView({
  report,
  rawRows,
  projectBinding,
  availableProjects = [],
  archiveEnabled = true,
  webMode,
  onToggleArchiveEnabled,
  initialArchivedInfo = null,
  initialArchiveError = null,
  onProjectsChanged,
  onArchived,
  onJumpToRecords,
  onBackToInput,
  onReselectRegulations,
  onCatalogUpdated,
}: ComplianceReportViewProps) {
  const isWebMode = webMode ?? isWebOnlyMode();
  const [filterMode, setFilterMode] = useState<ReportFilterMode>("all");
  const [groupMode, setGroupMode] = useState<ReportGroupMode>("by-regulation");
  const [archiveOpen, setArchiveOpen] = useState<boolean>(false);
  const [archiveProjectId, setArchiveProjectId] = useState<string>(
    projectBinding?.projectId ?? "",
  );
  const [archiveModelCode, setArchiveModelCode] = useState<string>(
    projectBinding?.modelCode ?? "",
  );
  const [newProjName, setNewProjName] = useState<string>("");
  const [archiving, setArchiving] = useState<boolean>(false);
  const [archiveError, setArchiveError] = useState<string | null>(initialArchiveError);
  const [exportStatus, setExportStatus] = useState<string | null>(null);
  const [exportError, setExportError] = useState<string | null>(null);
  const [archivedInfo, setArchivedInfo] = useState<{
    projectId: string;
    modelCode: string;
  } | null>(initialArchivedInfo);
  const [expandedRulesByKey, setExpandedRulesByKey] = useState<Record<string, boolean>>({});
  const toggleExpandedRules = (rowKey: string) => {
    setExpandedRulesByKey((prev) => ({ ...prev, [rowKey]: !prev[rowKey] }));
  };
  const [collapsedRegIds, setCollapsedRegIds] = useState<Record<string, boolean>>(() => {
    const initial: Record<string, boolean> = {};
    if (report.sections.length > 3) {
      for (const sec of report.sections) {
        if (!sec.summary.has_findings) {
          initial[sec.regulation_id] = true;
        }
      }
    }
    return initial;
  });

  const { summary, input_rows, sections, group_warnings } = report;
  const warnCount = summary.warn_count ?? 0;
  const missingCasCount = summary.missing_cas_count ?? 0;
  const undisclosedRows = input_rows.filter((r) => r.subject_kind === "UNDISCLOSED");
  const riskReviewTotal =
    summary.risk_count + summary.review_count + summary.not_whitelisted_count;

  const toggleSection = (regId: string) => {
    setCollapsedRegIds((prev) => ({
      ...prev,
      [regId]: !prev[regId],
    }));
  };

  const isSectionControlled = (sec: (typeof sections)[number]) =>
    sec.summary.has_findings ||
    sec.items.some((it) => it.outcome !== "NOT_LISTED" && it.outcome !== "NOT_APPLICABLE");

  const allSectionsExpanded =
    sections.length > 0 && sections.every((sec) => !collapsedRegIds[sec.regulation_id]);

  const controlledOnlyExpanded =
    sections.length > 0 &&
    sections.every((sec) =>
      isSectionControlled(sec)
        ? !collapsedRegIds[sec.regulation_id]
        : Boolean(collapsedRegIds[sec.regulation_id]),
    );

  const handleToggleAllSections = () => {
    if (allSectionsExpanded) {
      const next: Record<string, boolean> = {};
      for (const sec of sections) {
        next[sec.regulation_id] = true;
      }
      setCollapsedRegIds(next);
    } else {
      setCollapsedRegIds({});
    }
  };

  const handleExpandControlledOnly = () => {
    const next: Record<string, boolean> = {};
    for (const sec of sections) {
      if (!isSectionControlled(sec)) {
        next[sec.regulation_id] = true;
      }
    }
    setCollapsedRegIds(next);
  };

  const handleOpenOrQuickArchive = async () => {
    setArchiveError(null);
    if (!archiveEnabled) {
      setArchiveError("当前已关闭「检测后留档记录」，请先开启留档开关后再归档");
      return;
    }
    if (projectBinding?.projectId && projectBinding.modelCode.trim()) {
      setArchiving(true);
      try {
        await archiveProjectEvaluation(
          projectBinding.projectId,
          projectBinding.modelCode.trim(),
          report,
          rawRows,
        );
        setArchivedInfo({
          projectId: projectBinding.projectId,
          modelCode: projectBinding.modelCode.trim(),
        });
        onArchived?.(projectBinding.projectId, projectBinding.modelCode.trim());
      } catch (err: unknown) {
        setArchiveError(err instanceof Error ? err.message : String(err));
      } finally {
        setArchiving(false);
      }
      return;
    }
    setArchiveProjectId(availableProjects[0]?.id ?? "");
    setArchiveModelCode(projectBinding?.modelCode ?? "");
    setArchiveOpen(true);
  };

  const handleSubmitArchiveModal = async (event: React.FormEvent) => {
    event.preventDefault();
    if (archiving) return;
    setArchiveError(null);
    setArchiving(true);
    try {
      let targetPid = archiveProjectId.trim();
      if (!targetPid && newProjName.trim()) {
        const created = await createProjectRecord(newProjName.trim(), null);
        targetPid = created.id;
        onProjectsChanged?.();
      }
      if (!targetPid) {
        setArchiveError("请选择或新建归档项目");
        return;
      }
      if (!archiveModelCode.trim()) {
        setArchiveError("请填写配方 / 型号编号");
        return;
      }
      if (!archiveEnabled) {
        setArchiveError("当前已关闭「检测后留档记录」，请先开启留档开关后再归档");
        return;
      }
      await archiveProjectEvaluation(targetPid, archiveModelCode.trim(), report, rawRows);
      setArchivedInfo({
        projectId: targetPid,
        modelCode: archiveModelCode.trim(),
      });
      onArchived?.(targetPid, archiveModelCode.trim());
      setArchiveOpen(false);
      setNewProjName("");
    } catch (err: unknown) {
      setArchiveError(err instanceof Error ? err.message : String(err));
    } finally {
      setArchiving(false);
    }
  };

  const itemsByRowId = useMemo(() => {
    const map = new Map<
      string,
      Array<{
        regulationId: string;
        regulationName: string;
        countryRegion: string;
        industry: string;
        item: ComplianceCheckItem;
      }>
    >();

    for (const sec of sections) {
      for (const item of sec.items) {
        const list = map.get(item.row_id) ?? [];
        list.push({
          regulationId: sec.regulation_id,
          regulationName: sec.regulation_name_zh,
          countryRegion: sec.country_region,
          industry: sec.industry,
          item,
        });
        map.set(item.row_id, list);
      }
    }
    return map;
  }, [sections]);

  return (
    <section className="rpt-view" aria-label="基础核查报告">
      <div className="rpt-topbar">
        <div className="rpt-topbar-actions">
          <button type="button" className="cas-secondary-btn" onClick={onBackToInput}>
            <ArrowLeft size={14} strokeWidth={1.75} aria-hidden="true" />
            <span>返回</span>
          </button>
          <button type="button" className="cas-mini-btn" onClick={onReselectRegulations}>
            <SlidersHorizontal size={13} strokeWidth={1.75} aria-hidden="true" />
            <span>重选法规</span>
          </button>
          {!isWebMode && (
          <button
            type="button"
            className="cas-mini-btn"
            disabled={archiving || !archiveEnabled}
            title={!archiveEnabled ? "当前已关闭留档记录开关" : undefined}
            onClick={() => void handleOpenOrQuickArchive()}
          >
            <Archive size={13} strokeWidth={1.75} aria-hidden="true" />
            <span>
              {!archiveEnabled
                ? "留档已关闭"
                : archiving
                  ? "归档中…"
                  : projectBinding?.projectId && projectBinding.modelCode.trim()
                    ? `归档至 ${projectBinding.modelCode}`
                    : "归档到项目"}
            </span>
          </button>
          )}
          <ReportExportControl
            buildDocument={(scope) =>
              buildExportDocumentFromLiveReport(report, {
                scope,
                projectName: projectBinding?.projectName,
                customerName: projectBinding?.customerName,
                modelCode: projectBinding?.modelCode,
              })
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
          {!isWebMode && (
          <label className="cas-archive-toggle">
            <input
              type="checkbox"
              checked={archiveEnabled}
              onChange={(e) => void onToggleArchiveEnabled?.(e.target.checked)}
            />
            <span>留档记录</span>
          </label>
          )}
          {!isWebMode && archivedInfo && (
            <button
              type="button"
              className="prj-archived-link"
              onClick={() => onJumpToRecords?.(archivedInfo.projectId)}
            >
              <Check size={12} strokeWidth={2} aria-hidden="true" />
              <span>已完整归档（查看历史）</span>
            </button>
          )}
        </div>

        <div className="rpt-topbar-controls">
          <div className="rpt-seg-group" role="group" aria-label="结论筛选">
            <button
              type="button"
              className="rpt-seg-btn"
              aria-pressed={filterMode === "all"}
              onClick={() => setFilterMode("all")}
            >
              全部
            </button>
            <button
              type="button"
              className="rpt-seg-btn"
              aria-pressed={filterMode === "issues"}
              onClick={() => setFilterMode("issues")}
            >
              仅警示/超标
            </button>
            <button
              type="button"
              className="rpt-seg-btn"
              aria-pressed={filterMode === "controlled"}
              onClick={() => setFilterMode("controlled")}
            >
              仅受控
            </button>
          </div>

          {groupMode === "by-regulation" && sections.length > 0 && (
            <div className="rpt-seg-group" role="group" aria-label="法规展开折叠控制">
              <button
                type="button"
                className="rpt-seg-btn"
                aria-pressed={allSectionsExpanded}
                onClick={handleToggleAllSections}
              >
                {allSectionsExpanded ? "全部折叠" : "全部展开"}
              </button>
              <button
                type="button"
                className="rpt-seg-btn"
                aria-pressed={controlledOnlyExpanded && !allSectionsExpanded}
                onClick={handleExpandControlledOnly}
              >
                仅展开受控项
              </button>
            </div>
          )}

          <div className="rpt-seg-group" role="group" aria-label="展示视角">
            <button
              type="button"
              className="rpt-seg-btn"
              aria-pressed={groupMode === "by-regulation"}
              onClick={() => setGroupMode("by-regulation")}
            >
              按法规
            </button>
            <button
              type="button"
              className="rpt-seg-btn"
              aria-pressed={groupMode === "by-cas"}
              onClick={() => setGroupMode("by-cas")}
            >
              按物质
            </button>
          </div>
        </div>
      </div>

      {archiveError && !archiveOpen && (
        <div className="cas-error-notice" role="alert">
          {archiveError}
        </div>
      )}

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
            className="cas-modal-close"
            aria-label="关闭导出提示"
            onClick={() => setExportStatus(null)}
          >
            <X size={13} strokeWidth={1.75} aria-hidden="true" />
          </button>
        </div>
      )}

      <div className="rpt-summary-strip" data-verdict={summary.overall_verdict}>
        <div className="rpt-verdict-main">
          <strong className="rpt-verdict-title">{summary.verdict_label}</strong>
          <span className="rpt-verdict-scope">
            共核查 {summary.regulation_count} 部法规、{summary.cas_count} 项 CAS
          </span>
        </div>

        <div className="rpt-kpi-list">
          <span className="rpt-kpi-item" data-tone={summary.fail_count > 0 ? "fail" : "muted"}>
            超标 {summary.fail_count}
          </span>
          <span className="rpt-kpi-item" data-tone={missingCasCount > 0 ? "risk" : "muted"}>
            缺 CAS {missingCasCount}
          </span>
          <span className="rpt-kpi-item" data-tone={riskReviewTotal > 0 ? "risk" : "muted"}>
            待核实 {riskReviewTotal}
          </span>
          <span className="rpt-kpi-item" data-tone={warnCount > 0 ? "risk" : "muted"}>
            受限警示 {warnCount}
          </span>
          <span
            className="rpt-kpi-item"
            data-tone={summary.qualitative_count > 0 ? "qual" : "muted"}
          >
            查限值 {summary.qualitative_count}
          </span>
          <span className="rpt-kpi-item" data-tone={summary.pass_count > 0 ? "pass" : "muted"}>
            达标 {summary.pass_count}
          </span>
          {(summary.not_applicable_count ?? 0) > 0 && (
            <span className="rpt-kpi-item" data-tone="muted">
              场景不适用 {summary.not_applicable_count}
            </span>
          )}
          <span className="rpt-kpi-item" data-tone="muted">
            未受控 {summary.not_listed_count}
          </span>
        </div>
      </div>

      {undisclosedRows.length > 0 && (
        <div
          className="rpt-warnings-box"
          role="region"
          aria-label="缺失 CAS 号风险提示"
        >
          <div className="rpt-warnings-head">
            <strong>缺失 CAS 号待核实提示（{undisclosedRows.length} 项未披露组分）</strong>
            <span>系统仅能对真实 CAS 号进行自动清单比对，商业机密或未披露项须向供应商索取真实 CAS 号或书面无害声明</span>
          </div>
          <ul className="rpt-warnings-list">
            {undisclosedRows.map((row) => (
              <li
                key={`missing-cas-${row.row_id}`}
                className="rpt-warning-row"
                data-outcome="MISSING_CAS"
              >
                <div className="rpt-warning-text">
                  <strong>第 {String(row.row_number).padStart(2, "0")} 行（{row.cas_no}）</strong>
                  ：录入含量 {row.input_display}，因缺乏具体 CAS 号无法比对所选法规清单。
                </div>
              </li>
            ))}
          </ul>
        </div>
      )}

      {group_warnings.length > 0 && (
        <div
          className="rpt-warnings-box"
          role="region"
          aria-label="同组或重复合并警示"
          title="按单一配方全量合并估算；若各行来自独立部件送测，请以单行判定为准"
        >
          <div className="rpt-warnings-head">
            <strong>同组 / 重复合并警示（{group_warnings.length} 项）</strong>
          </div>
          <ul className="rpt-warnings-list">
            {group_warnings.map((warning) => (
              <li
                key={`${warning.regulation_id}-${warning.aggregation_key}`}
                className="rpt-warning-row"
                data-outcome={warning.outcome}
              >
                <div className="rpt-warning-text">
                  <strong>{warning.regulation_name_zh}</strong>：{warning.message}
                </div>
              </li>
            ))}
          </ul>
        </div>
      )}

      <div className="rpt-scroll-area">
        {groupMode === "by-regulation" ? (
          <div className="rpt-section-stack">
            {sections.map((sec) => {
              const visibleItems = sec.items.filter((item) => matchesFilter(item, filterMode));
              const isCollapsed = Boolean(collapsedRegIds[sec.regulation_id]);
              const secIssueCount =
                sec.summary.fail_count +
                sec.summary.risk_count +
                sec.summary.review_count +
                sec.summary.not_whitelisted_count;

              return (
                <article
                  key={sec.regulation_id}
                  className="rpt-group"
                  data-collapsed={isCollapsed ? "true" : "false"}
                >
                  <button
                    type="button"
                    className="rpt-group-head"
                    aria-expanded={!isCollapsed}
                    onClick={() => toggleSection(sec.regulation_id)}
                  >
                    <ChevronDown
                      size={15}
                      strokeWidth={1.75}
                      className="rpt-group-chevron"
                      aria-hidden="true"
                    />
                    <div className="rpt-group-title-wrap">
                      <span className="rpt-group-title">{sec.regulation_name_zh}</span>
                      <span className="rpt-group-meta">
                        {sec.country_region} / {sec.industry}（{sec.version}）
                      </span>
                    </div>
                    <div className="rpt-group-tallies">
                      {sec.summary.fail_count > 0 && (
                        <span className="rpt-kpi-item" data-tone="fail">
                          超标 {sec.summary.fail_count}
                        </span>
                      )}
                      {(sec.summary.missing_cas_count ?? 0) > 0 && (
                        <span className="rpt-kpi-item" data-tone="risk">
                          缺 CAS {sec.summary.missing_cas_count}
                        </span>
                      )}
                      {secIssueCount - sec.summary.fail_count > 0 && (
                        <span className="rpt-kpi-item" data-tone="risk">
                          待核实 {secIssueCount - sec.summary.fail_count}
                        </span>
                      )}
                      {(sec.summary.warn_count ?? 0) > 0 && (
                        <span className="rpt-kpi-item" data-tone="risk">
                          受限警示 {sec.summary.warn_count}
                        </span>
                      )}
                      {sec.summary.qualitative_count > 0 && (
                        <span className="rpt-kpi-item" data-tone="qual">
                          查限值 {sec.summary.qualitative_count}
                        </span>
                      )}
                      {sec.summary.pass_count > 0 && (
                        <span className="rpt-kpi-item" data-tone="pass">
                          达标 {sec.summary.pass_count}
                        </span>
                      )}
                      {(sec.summary.not_applicable_count ?? 0) > 0 && (
                        <span className="rpt-kpi-item" data-tone="muted">
                          不适用 {sec.summary.not_applicable_count}
                        </span>
                      )}
                      {sec.summary.not_listed_count > 0 && (
                        <span className="rpt-kpi-item" data-tone="muted">
                          未受控 {sec.summary.not_listed_count}
                        </span>
                      )}
                    </div>
                  </button>

                  {!isCollapsed && (
                    <div className="rpt-table-wrap">
                      {visibleItems.length === 0 ? (
                        <div className="rpt-empty-filter">
                          当前筛选条件下，该法规无匹配记录
                        </div>
                      ) : (
                        <table className="rpt-table">
                          <thead>
                            <tr>
                              <th className="rpt-col-idx">序号</th>
                              <th className="rpt-col-cas">CAS 号</th>
                              <th className="rpt-col-zhname">中文名称</th>
                              <th className="rpt-col-input">录入含量</th>
                              <th className="rpt-col-hit">命中物质 / 管控组</th>
                              <th className="rpt-col-limit">法规限值</th>
                              <th className="rpt-col-outcome">核查结论</th>
                            </tr>
                          </thead>
                          <tbody>
                            {visibleItems.map((item) => {
                              const showConverted =
                                Boolean(item.converted_ppm_display) &&
                                !item.input_display.endsWith(" ppm") &&
                                item.converted_ppm_display !== item.input_display;
                              const showSpecialRuleMode =
                                Boolean(item.primary_rule_mode) &&
                                item.primary_rule_mode !== "BLACKLIST";

                              return (
                              <tr key={`${sec.regulation_id}-${item.row_id}`} data-outcome={item.outcome}>
                                <td className="rpt-col-idx">
                                  {String(item.row_number).padStart(2, "0")}
                                </td>
                                <td className="rpt-col-cas rpt-mono">{item.cas_no}</td>
                                <td className="rpt-col-zhname">
                                  {item.subject_kind === "UNDISCLOSED" || item.outcome === "MISSING_CAS" ? (
                                    <span className="rpt-muted">
                                      {item.substance_name_zh
                                        ? `${item.substance_name_zh}（缺 CAS 号）`
                                        : "未披露组分（缺 CAS 号）"}
                                    </span>
                                  ) : (
                                    <SubstanceNameCell
                                      casNo={item.cas_no}
                                      nameZh={item.substance_name_zh}
                                      nameEn={item.substance_name_en}
                                      aliasesZh={item.substance_aliases_zh}
                                      source={item.substance_name_source}
                                      allowOnlineLookup={!isWebMode}
                                      readOnlyCatalog={isWebMode}
                                      onCatalogUpdated={onCatalogUpdated}
                                    />
                                  )}
                                </td>
                                <td className="rpt-col-input">
                                  <div className="rpt-cell-main">{item.input_display}</div>
                                  {showConverted && (
                                    <div className="rpt-cell-sub">{item.converted_ppm_display}</div>
                                  )}
                                </td>
                                <td className="rpt-col-hit">
                                  {item.matched_rule_count === 0 ? (
                                    <span className="rpt-muted">—</span>
                                  ) : (
                                    <>
                                      <div className="rpt-cell-main">
                                        {item.primary_substance_name ?? item.cas_no}
                                      </div>
                                      <div className="rpt-cell-sub">
                                        {item.primary_group_name ?? "独立条目"}
                                        {item.matched_rule_count > 1
                                          ? `（${item.matched_rule_count} 条）`
                                          : ""}
                                      </div>
                                    </>
                                  )}
                                </td>
                                <td className="rpt-col-limit">
                                  <div className="rpt-cell-main">
                                    {formatDisplayLimit(
                                      item.limit_display,
                                      item.primary_control_type,
                                    )}
                                  </div>
                                  {(showSpecialRuleMode || item.primary_control_type) && (
                                    <div className="rpt-cell-sub">
                                      {formatControlOrMode(
                                        item.primary_rule_mode,
                                        item.primary_control_type,
                                      )}
                                    </div>
                                  )}
                                </td>
                                <td className="rpt-col-outcome" title={item.explanation}>
                                  <div className="rpt-outcome-line" data-outcome={item.outcome}>
                                    <strong>{item.outcome_label}</strong>
                                  </div>
                                  {item.outcome !== "NOT_LISTED" && item.outcome !== "PASS" && (
                                    <div className="rpt-outcome-note">
                                      {formatOutcomeHeadline(item)}
                                    </div>
                                  )}
                                  {shouldShowSeparateScope(item) && (
                                    <div className="rpt-cell-scope">条件：{item.scope_note}</div>
                                  )}
                                  {item.matched_rules.length > 1 && (
                                    <div className="rpt-multi-rules">
                                      <button
                                        type="button"
                                        className="rpt-multi-toggle"
                                        onClick={() =>
                                          toggleExpandedRules(`${sec.regulation_id}-${item.row_id}`)
                                        }
                                      >
                                        {expandedRulesByKey[`${sec.regulation_id}-${item.row_id}`]
                                          ? "收起"
                                          : `展开全部 ${item.matched_rules.length} 条命中条款`}
                                      </button>
                                      {expandedRulesByKey[`${sec.regulation_id}-${item.row_id}`] && (
                                        <ul className="rpt-multi-list">
                                          {item.matched_rules.map((mr) => (
                                            <li key={mr.rule_id} data-outcome={mr.outcome}>
                                              <strong>{mr.limit_display}</strong>
                                              {mr.scope ? `（${mr.scope}）` : ""}：{mr.explanation}
                                            </li>
                                          ))}
                                        </ul>
                                      )}
                                    </div>
                                  )}
                                </td>
                              </tr>
                              );
                            })}
                          </tbody>
                        </table>
                      )}
                    </div>
                  )}
                </article>
              );
            })}
          </div>
        ) : (
          <div className="rpt-section-stack">
            {input_rows.map((inputRow) => {
              const allEntries = itemsByRowId.get(inputRow.row_id) ?? [];
              const visibleEntries = allEntries.filter((entry) =>
                matchesFilter(entry.item, filterMode),
              );
              if (visibleEntries.length === 0) {
                return null;
              }

              const aliasesPreview = parseDistinctAliases(
                inputRow.substance_name_zh,
                inputRow.substance_aliases_zh,
              ).slice(0, 2);
              const headerTooltip = buildSubstanceTooltip(
                inputRow.substance_name_zh,
                inputRow.substance_name_en,
                inputRow.substance_aliases_zh,
                inputRow.substance_name_source,
              );

              return (
                <article key={inputRow.row_id} className="rpt-group">
                  <div className="rpt-group-head rpt-group-head-static" title={headerTooltip || undefined}>
                    <div className="rpt-group-title-wrap">
                      <span className="rpt-group-title">
                        {String(inputRow.row_number).padStart(2, "0")}{" "}
                        <span className="rpt-mono">{inputRow.cas_no}</span>
                        {inputRow.substance_name_zh
                          ? `（${inputRow.substance_name_zh}）`
                          : inputRow.subject_kind === "UNDISCLOSED"
                            ? `（${inputRow.material_note ? `${inputRow.material_note}，` : ""}缺 CAS 待核实）`
                            : ""}
                      </span>
                      <span className="rpt-group-meta">
                        {aliasesPreview.length > 0 ? `常用名：${aliasesPreview.join(" / ")}，` : ""}
                        {inputRow.input_display}
                        {inputRow.converted_ppm_display &&
                        !inputRow.input_display.endsWith(" ppm") &&
                        inputRow.converted_ppm_display !== inputRow.input_display
                          ? ` (${inputRow.converted_ppm_display})`
                          : ""}
                      </span>
                    </div>
                    {!inputRow.substance_name_zh && inputRow.subject_kind !== "UNDISCLOSED" && (
                      <SubstanceNameCell
                        casNo={inputRow.cas_no}
                        nameZh={inputRow.substance_name_zh}
                        nameEn={inputRow.substance_name_en}
                        aliasesZh={inputRow.substance_aliases_zh}
                        source={inputRow.substance_name_source}
                        allowOnlineLookup={!isWebMode}
                        readOnlyCatalog={isWebMode}
                        onCatalogUpdated={onCatalogUpdated}
                      />
                    )}
                  </div>
                  <div className="rpt-table-wrap">
                    <table className="rpt-table rpt-table-by-cas">
                      <thead>
                        <tr>
                          <th className="rpt-col-reg">法律法规</th>
                          <th className="rpt-col-region">市场 / 行业</th>
                          <th className="rpt-col-hit">命中物质 / 管控组</th>
                          <th className="rpt-col-limit">法规限值</th>
                          <th className="rpt-col-outcome">核查结论</th>
                        </tr>
                      </thead>
                      <tbody>
                        {visibleEntries.map(({ regulationId, regulationName, countryRegion, industry, item }) => (
                          <tr key={`${inputRow.row_id}-${regulationId}`} data-outcome={item.outcome}>
                            <td className="rpt-col-reg">{regulationName}</td>
                            <td className="rpt-col-region">
                              {countryRegion} / {industry}
                            </td>
                            <td className="rpt-col-hit">
                              {item.matched_rule_count === 0 ? (
                                <span className="rpt-muted">—</span>
                              ) : (
                                <>
                                  <div className="rpt-cell-main">
                                    {item.primary_substance_name ?? item.cas_no}
                                  </div>
                                  <div className="rpt-cell-sub">
                                    {item.primary_group_name ?? "独立条目"}
                                  </div>
                                </>
                              )}
                            </td>
                            <td className="rpt-col-limit">
                              <div className="rpt-cell-main">
                                {formatDisplayLimit(item.limit_display, item.primary_control_type)}
                              </div>
                              {((item.primary_rule_mode && item.primary_rule_mode !== "BLACKLIST") ||
                                item.primary_control_type) && (
                                <div className="rpt-cell-sub">
                                  {formatControlOrMode(
                                    item.primary_rule_mode,
                                    item.primary_control_type,
                                  )}
                                </div>
                              )}
                            </td>
                            <td className="rpt-col-outcome" title={item.explanation}>
                              <div className="rpt-outcome-line" data-outcome={item.outcome}>
                                <strong>{item.outcome_label}</strong>
                              </div>
                              {item.outcome !== "NOT_LISTED" && item.outcome !== "PASS" && (
                                <div className="rpt-outcome-note">
                                  {formatOutcomeHeadline(item)}
                                </div>
                              )}
                              {shouldShowSeparateScope(item) && (
                                <div className="rpt-cell-scope">条件：{item.scope_note}</div>
                              )}
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </article>
              );
            })}
            {input_rows.every((row) =>
              (itemsByRowId.get(row.row_id) ?? []).every(
                (entry) => !matchesFilter(entry.item, filterMode),
              ),
            ) && (
              <div className="rpt-empty-filter">当前筛选条件下暂无匹配核查记录</div>
            )}
          </div>
        )}
      </div>

      {!isWebMode && archiveOpen && (
        <div
          className="cas-modal-backdrop"
          role="presentation"
          onClick={(e) => {
            if (e.target === e.currentTarget) setArchiveOpen(false);
          }}
        >
          <form
            className="cas-modal-dialog prj-modal-dialog"
            role="dialog"
            aria-modal="true"
            aria-labelledby="prj-archive-title"
            onSubmit={(e) => void handleSubmitArchiveModal(e)}
          >
            <div className="cas-modal-header">
              <h2 id="prj-archive-title" className="cas-section-title">
                归档至项目历史
              </h2>
              <button
                type="button"
                className="cas-modal-close"
                aria-label="关闭归档弹窗"
                onClick={() => setArchiveOpen(false)}
              >
                <X size={16} strokeWidth={1.75} aria-hidden="true" />
              </button>
            </div>
            <div className="prj-modal-body">
              <label className="upd-field">
                <span className="upd-field-label">选择已有项目</span>
                <select
                  className="reg-select-control"
                  value={archiveProjectId}
                  onChange={(e) => setArchiveProjectId(e.target.value)}
                >
                  <option value="">新建项目…</option>
                  {availableProjects.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.name}
                      {p.customer_name ? ` (${p.customer_name})` : ""}
                    </option>
                  ))}
                </select>
              </label>

              {!archiveProjectId && (
                <label className="upd-field">
                  <span className="upd-field-label">新项目名称</span>
                  <input
                    type="text"
                    className="prj-input"
                    value={newProjName}
                    onChange={(e) => setNewProjName(e.target.value)}
                    placeholder="填写新建项目名称"
                  />
                </label>
              )}

              <label className="upd-field">
                <span className="upd-field-label">配方 / 型号编号</span>
                <input
                  type="text"
                  className="prj-input"
                  value={archiveModelCode}
                  onChange={(e) => setArchiveModelCode(e.target.value)}
                  placeholder="如 WP-2026A"
                  required
                />
              </label>

              <div className="prj-sanitized-banner">
                完整留档本次输入 CAS、含量数值与合规判定依据至当前隔离工作区
              </div>

              {archiveError && (
                <div className="cas-modal-error" role="alert">
                  {archiveError}
                </div>
              )}
            </div>
            <div className="cas-modal-footer cas-modal-footer-end">
              <div className="cas-modal-footer-actions">
                <button
                  type="button"
                  className="cas-secondary-btn"
                  onClick={() => setArchiveOpen(false)}
                >
                  取消
                </button>
                <button type="submit" className="cas-primary-btn" disabled={archiving}>
                  {archiving ? "保存中…" : "确认归档"}
                </button>
              </div>
            </div>
          </form>
        </div>
      )}
    </section>
  );
}
