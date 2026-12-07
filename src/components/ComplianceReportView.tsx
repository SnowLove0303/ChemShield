import { useMemo, useState } from "react";
import { ArrowLeft, ChevronDown, SlidersHorizontal } from "lucide-react";
import {
  lookupCasOnlineFallback,
  saveCasCatalogEntry,
  type CasNameMetadata,
} from "../services/cas";
import type { CheckOutcome, ComplianceCheckItem, ComplianceReport } from "../services/report";

export interface ComplianceReportViewProps {
  report: ComplianceReport;
  onBackToInput: () => void;
  onReselectRegulations: () => void;
  onCatalogUpdated: (casNo: string, meta: CasNameMetadata) => void;
}

type ReportFilterMode = "all" | "issues" | "controlled";
type ReportGroupMode = "by-regulation" | "by-cas";

const RULE_MODE_LABELS: Record<string, string> = {
  BLACKLIST: "禁用 / 限值",
  GROUP_SUM: "同组加和限值",
  WHITELIST: "准用白名单",
  CONDITIONAL: "条件限制",
};

const NAME_SOURCE_LABELS: Record<string, string> = {
  IECSC: "IECSC 名录",
  REGULATION_LIBRARY: "全库法规",
  MATCHED_RULE: "命中法规",
  WIKIDATA: "Wikidata",
  WIKIDATA_PUBCHEM: "Wikidata",
  PUBCHEM: "PubChem",
  MANUAL: "手工补充",
};

function formatNameSource(source: string | null): string | null {
  if (!source) return null;
  return NAME_SOURCE_LABELS[source] ?? source;
}

function isIssueOutcome(outcome: CheckOutcome): boolean {
  return (
    outcome === "FAIL" ||
    outcome === "RISK" ||
    outcome === "REVIEW_REQUIRED" ||
    outcome === "NOT_WHITELISTED"
  );
}

function matchesFilter(item: ComplianceCheckItem, filterMode: ReportFilterMode): boolean {
  if (filterMode === "all") return true;
  if (filterMode === "issues") return isIssueOutcome(item.outcome);
  return item.outcome !== "NOT_LISTED";
}

function formatRuleMode(mode: string | null): string {
  if (!mode) return "";
  return RULE_MODE_LABELS[mode] ?? mode;
}

export function ComplianceReportView({
  report,
  onBackToInput,
  onReselectRegulations,
  onCatalogUpdated,
}: ComplianceReportViewProps) {
  const [filterMode, setFilterMode] = useState<ReportFilterMode>("all");
  const [groupMode, setGroupMode] = useState<ReportGroupMode>("by-regulation");
  const [lookingUpCas, setLookingUpCas] = useState<Record<string, boolean>>({});
  const [lookupErrorByCas, setLookupErrorByCas] = useState<Record<string, string>>({});
  const [editingCas, setEditingCas] = useState<string | null>(null);
  const [editingDraft, setEditingDraft] = useState<string>("");
  const [savingCas, setSavingCas] = useState<boolean>(false);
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
  const riskReviewTotal =
    summary.risk_count + summary.review_count + summary.not_whitelisted_count;

  const toggleSection = (regId: string) => {
    setCollapsedRegIds((prev) => ({
      ...prev,
      [regId]: !prev[regId],
    }));
  };

  const handleOnlineLookup = async (casNo: string) => {
    setLookupErrorByCas((prev) => {
      const next = { ...prev };
      delete next[casNo];
      return next;
    });
    setLookingUpCas((prev) => ({ ...prev, [casNo]: true }));
    try {
      const meta = await lookupCasOnlineFallback(casNo);
      onCatalogUpdated(casNo, meta);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err ?? "联网查询失败");
      setLookupErrorByCas((prev) => ({ ...prev, [casNo]: msg }));
    } finally {
      setLookingUpCas((prev) => ({ ...prev, [casNo]: false }));
    }
  };

  const startEditName = (casNo: string, currentZh: string | null) => {
    setEditingCas(casNo);
    setEditingDraft(currentZh ?? "");
    setLookupErrorByCas((prev) => {
      const next = { ...prev };
      delete next[casNo];
      return next;
    });
  };

  const handleSaveManualName = async (casNo: string, currentEn: string | null) => {
    const clean = editingDraft.trim();
    if (!clean || savingCas) return;
    setSavingCas(true);
    try {
      const meta = await saveCasCatalogEntry(casNo, clean, currentEn, "MANUAL");
      onCatalogUpdated(casNo, meta);
      setEditingCas(null);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err ?? "保存失败");
      setLookupErrorByCas((prev) => ({ ...prev, [casNo]: msg }));
    } finally {
      setSavingCas(false);
    }
  };

  const renderSubstanceNameBlock = (
    casNo: string,
    nameZh: string | null,
    nameEn: string | null,
    source: string | null,
  ) => {
    const isBusy = Boolean(lookingUpCas[casNo]);
    const isEditing = editingCas === casNo;
    const errText = lookupErrorByCas[casNo];
    const sourceLabel = formatNameSource(source);
    const tooltip = [nameZh, nameEn, sourceLabel ? `来源：${sourceLabel}` : null]
      .filter(Boolean)
      .join(" · ");

    if (isEditing) {
      return (
        <div className="rpt-inline-edit">
          <input
            type="text"
            className="cas-cell-input rpt-inline-input"
            value={editingDraft}
            onChange={(event) => setEditingDraft(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                void handleSaveManualName(casNo, nameEn);
              } else if (event.key === "Escape") {
                setEditingCas(null);
              }
            }}
            placeholder="输入中文名称"
            aria-label={`编辑 ${casNo} 中文名称`}
          />
          <div className="rpt-inline-actions">
            <button
              type="button"
              className="rpt-inline-link"
              disabled={!editingDraft.trim() || savingCas}
              onClick={() => void handleSaveManualName(casNo, nameEn)}
            >
              保存
            </button>
            <button
              type="button"
              className="rpt-inline-link rpt-inline-muted"
              onClick={() => setEditingCas(null)}
            >
              取消
            </button>
          </div>
        </div>
      );
    }

    if (nameZh) {
      return (
        <div className="rpt-zhname-row" title={tooltip || undefined}>
          <span className="rpt-cell-main">{nameZh}</span>
          <button
            type="button"
            className="rpt-inline-link rpt-inline-muted rpt-hover-edit"
            onClick={() => startEditName(casNo, nameZh)}
          >
            改名
          </button>
        </div>
      );
    }

    return (
      <div className="rpt-zhname-cell">
        <div className="rpt-cell-main">
          <span className="rpt-muted">暂未收录</span>
        </div>
        {nameEn && (
          <div className="rpt-cell-sub" title={nameEn}>
            {nameEn}
          </div>
        )}
        <div className="rpt-inline-actions">
          <button
            type="button"
            className="rpt-inline-link"
            disabled={isBusy}
            onClick={() => void handleOnlineLookup(casNo)}
          >
            {isBusy ? "查询中…" : "联网查名称"}
          </button>
          <button
            type="button"
            className="rpt-inline-link rpt-inline-muted"
            onClick={() => startEditName(casNo, nameZh)}
          >
            补充中文名
          </button>
        </div>
        {errText && <div className="rpt-inline-err">{errText}</div>}
      </div>
    );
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
            <span>返回修改 CAS</span>
          </button>
          <button type="button" className="cas-mini-btn" onClick={onReselectRegulations}>
            <SlidersHorizontal size={13} strokeWidth={1.75} aria-hidden="true" />
            <span>重选法规</span>
          </button>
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
              仅超标与风险
            </button>
            <button
              type="button"
              className="rpt-seg-btn"
              aria-pressed={filterMode === "controlled"}
              onClick={() => setFilterMode("controlled")}
            >
              仅命中受控
            </button>
          </div>

          <div className="rpt-seg-group" role="group" aria-label="展示视角">
            <button
              type="button"
              className="rpt-seg-btn"
              aria-pressed={groupMode === "by-regulation"}
              onClick={() => setGroupMode("by-regulation")}
            >
              按法规查看
            </button>
            <button
              type="button"
              className="rpt-seg-btn"
              aria-pressed={groupMode === "by-cas"}
              onClick={() => setGroupMode("by-cas")}
            >
              按物质汇总
            </button>
          </div>
        </div>
      </div>

      <div className="rpt-summary-strip" data-verdict={summary.overall_verdict}>
        <div className="rpt-verdict-main">
          <span className="rpt-verdict-dot" aria-hidden="true" />
          <strong className="rpt-verdict-title">{summary.verdict_label}</strong>
          <span className="rpt-verdict-scope">
            已比对 {summary.regulation_count} 部法规 · {summary.cas_count} 行有效 CAS
          </span>
        </div>

        <div className="rpt-kpi-list">
          <span className="rpt-kpi-item" data-tone={summary.fail_count > 0 ? "fail" : "muted"}>
            明确超标 {summary.fail_count}
          </span>
          <span className="rpt-kpi-item" data-tone={riskReviewTotal > 0 ? "risk" : "muted"}>
            风险/待核实 {riskReviewTotal}
          </span>
          <span
            className="rpt-kpi-item"
            data-tone={summary.qualitative_count > 0 ? "qual" : "muted"}
          >
            仅查限值 {summary.qualitative_count}
          </span>
          <span className="rpt-kpi-item" data-tone={summary.pass_count > 0 ? "pass" : "muted"}>
            达标 {summary.pass_count}
          </span>
          <span className="rpt-kpi-item" data-tone="muted">
            未受控 {summary.not_listed_count}
          </span>
        </div>
      </div>

      {group_warnings.length > 0 && (
        <div className="rpt-warnings-box" role="region" aria-label="同组或重复物质合并提醒">
          <div className="rpt-warnings-head">
            <strong>同组 / 重复物质累计参考提醒（{group_warnings.length} 项）</strong>
            <span>按单一配方全量合并估算；若各行来自独立部件送测，请以单行判定为准</span>
          </div>
          <ul className="rpt-warnings-list">
            {group_warnings.map((warning) => (
              <li
                key={`${warning.regulation_id}-${warning.aggregation_key}`}
                className="rpt-warning-row"
                data-outcome={warning.outcome}
              >
                <span className="rpt-status-dot" aria-hidden="true" />
                <div className="rpt-warning-text">
                  <strong>[{warning.regulation_name_zh}]</strong> {warning.message}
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
                        {sec.country_region} · {sec.industry} · {sec.version}
                      </span>
                    </div>
                    <div className="rpt-group-tallies">
                      {sec.summary.fail_count > 0 && (
                        <span className="rpt-kpi-item" data-tone="fail">
                          超标 {sec.summary.fail_count}
                        </span>
                      )}
                      {secIssueCount - sec.summary.fail_count > 0 && (
                        <span className="rpt-kpi-item" data-tone="risk">
                          风险/核实 {secIssueCount - sec.summary.fail_count}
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
                              <th className="rpt-col-note">原料 / 备注</th>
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
                                  {renderSubstanceNameBlock(
                                    item.cas_no,
                                    item.substance_name_zh,
                                    item.substance_name_en,
                                    item.substance_name_source,
                                  )}
                                </td>
                                <td className="rpt-col-note">{item.material_note ?? "—"}</td>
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
                                  <div className="rpt-cell-main">{item.limit_display}</div>
                                  {showSpecialRuleMode && (
                                    <div className="rpt-cell-sub">
                                      {formatRuleMode(item.primary_rule_mode)}
                                    </div>
                                  )}
                                </td>
                                <td className="rpt-col-outcome">
                                  <div className="rpt-outcome-line" data-outcome={item.outcome}>
                                    <span className="rpt-status-dot" aria-hidden="true" />
                                    <strong>{item.outcome_label}</strong>
                                  </div>
                                  {item.outcome === "RISK" && (
                                    <div className="rpt-cell-sub">区间/边界可能越限，请核实精确含量</div>
                                  )}
                                  {item.scope_note && (
                                    <div className="rpt-cell-scope">适用条件：{item.scope_note}</div>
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

              return (
                <article key={inputRow.row_id} className="rpt-group">
                  <div className="rpt-group-head rpt-group-head-static">
                    <div className="rpt-group-title-wrap">
                      <span className="rpt-group-title">
                        #{String(inputRow.row_number).padStart(2, "0")}{" "}
                        <span className="rpt-mono">{inputRow.cas_no}</span>
                        {inputRow.substance_name_zh ? ` · ${inputRow.substance_name_zh}` : ""}
                      </span>
                      <span className="rpt-group-meta" title={inputRow.substance_name_en ?? undefined}>
                        {inputRow.material_note ? `${inputRow.material_note} · ` : ""}
                        {inputRow.input_display}
                        {inputRow.converted_ppm_display &&
                        !inputRow.input_display.endsWith(" ppm") &&
                        inputRow.converted_ppm_display !== inputRow.input_display
                          ? ` (${inputRow.converted_ppm_display})`
                          : ""}
                      </span>
                    </div>
                    {!inputRow.substance_name_zh && (
                      <div className="rpt-inline-actions">
                        <button
                          type="button"
                          className="rpt-inline-link"
                          disabled={Boolean(lookingUpCas[inputRow.cas_no])}
                          onClick={() => void handleOnlineLookup(inputRow.cas_no)}
                        >
                          {lookingUpCas[inputRow.cas_no] ? "查询中…" : "联网查名称"}
                        </button>
                      </div>
                    )}
                  </div>
                  <div className="rpt-table-wrap">
                    <table className="rpt-table">
                      <thead>
                        <tr>
                          <th className="rpt-col-reg">法律法规</th>
                          <th className="rpt-col-region">国家 · 行业</th>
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
                              {countryRegion} · {industry}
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
                              <div className="rpt-cell-main">{item.limit_display}</div>
                              {item.primary_rule_mode && item.primary_rule_mode !== "BLACKLIST" && (
                                <div className="rpt-cell-sub">
                                  {formatRuleMode(item.primary_rule_mode)}
                                </div>
                              )}
                            </td>
                            <td className="rpt-col-outcome">
                              <div className="rpt-outcome-line" data-outcome={item.outcome}>
                                <span className="rpt-status-dot" aria-hidden="true" />
                                <strong>{item.outcome_label}</strong>
                              </div>
                              {item.outcome === "RISK" && (
                                <div className="rpt-cell-sub">区间/边界可能越限，请核实精确含量</div>
                              )}
                              {item.scope_note && (
                                <div className="rpt-cell-scope">适用条件：{item.scope_note}</div>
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
    </section>
  );
}
