import { useEffect, useMemo, useState } from "react";
import { ArrowLeft, ChevronDown, ChevronRight, RotateCcw, Search, X } from "lucide-react";
import {
  fetchRegulationDetail,
  type RegulationDetailResponse,
  type RegulationProfile,
  type RegulationRuleDetail,
} from "../services/regulations";

export interface RegulationDetailViewProps {
  regulationId: string;
  onBack: () => void;
  initialDetail?: RegulationDetailResponse;
}

type DetailViewMode = "grouped" | "flat";

interface RuleGroupSection {
  key: string;
  title: string;
  code: string | null;
  limitSummary: string | null;
  rules: RegulationRuleDetail[];
}

const UNGROUPED_KEY = "__UNGROUPED__";

const PROFILE_ROWS: ReadonlyArray<{
  key: keyof Pick<
    RegulationProfile,
    | "applicable_scenarios"
    | "controlled_objects"
    | "core_requirements"
    | "exemption_rules"
    | "calculation_method"
  >;
  label: string;
  emphasis?: boolean;
}> = [
  { key: "applicable_scenarios", label: "适用情况", emphasis: true },
  { key: "controlled_objects", label: "管什么" },
  { key: "core_requirements", label: "限值要求" },
  { key: "exemption_rules", label: "例外豁免" },
  { key: "calculation_method", label: "怎么算/测" },
];

const RULE_MODE_LABELS: Record<string, string> = {
  BLACKLIST: "禁用/限量",
  GROUP_SUM: "分组加和",
  WHITELIST: "白名单许可",
  CONDITIONAL: "条件限制",
};

function formatRuleMode(mode: string): string {
  return RULE_MODE_LABELS[mode] ?? mode;
}

const CONTROL_TYPE_LIMIT_LABELS: Record<string, string> = {
  EXPOSURE_LABEL: "按暴露量贴标",
  CUSTOMER_LIST: "企业管控清单",
  SCENARIO_BAN: "特定用途禁用",
  TRAINING_OR_PROCESS: "工艺/培训要求",
  TIERED_LIMIT: "多品类分级",
  BAN: "全面禁用",
};

function formatRuleControlOrMode(mode: string, controlType?: string | null): string {
  if (controlType && CONTROL_TYPE_LIMIT_LABELS[controlType]) {
    return CONTROL_TYPE_LIMIT_LABELS[controlType];
  }
  return formatRuleMode(mode);
}

function formatLimit(
  limitValue: number | null,
  limitUnit: string,
  ruleMode?: string,
  controlType?: string | null,
  limitText?: string | null,
): string {
  if (limitValue === null || limitValue === undefined) {
    const explicit = limitText?.trim();
    if (explicit) return explicit;
    if (controlType && CONTROL_TYPE_LIMIT_LABELS[controlType]) {
      return CONTROL_TYPE_LIMIT_LABELS[controlType];
    }
    if (ruleMode === "WHITELIST") return "准用";
    if (ruleMode === "CONDITIONAL") return "按适用条件";
    return "全面禁用";
  }
  const numText = Number.isInteger(limitValue) ? String(limitValue) : String(limitValue);
  return `${numText} ${limitUnit}`;
}

function formatUpdatedDate(raw: string): string {
  const trimmed = raw.trim();
  return trimmed.length >= 10 ? trimmed.slice(0, 10) : trimmed;
}

export function groupRulesByCategory(rules: RegulationRuleDetail[]): RuleGroupSection[] {
  const sections: RuleGroupSection[] = [];
  const sectionMap = new Map<string, RuleGroupSection>();

  for (const rule of rules) {
    const key = rule.group_code ?? UNGROUPED_KEY;
    let section = sectionMap.get(key);
    if (!section) {
      section = {
        key,
        title: rule.group_name_zh ?? "独立管控条目",
        code: rule.group_code,
        limitSummary: null,
        rules: [],
      };
      sectionMap.set(key, section);
      sections.push(section);
    }
    section.rules.push(rule);
  }

  for (const section of sections) {
    const distinctLimits = new Set(
      section.rules.map((r) =>
        formatLimit(r.limit_value, r.limit_unit, r.rule_mode, r.control_type, r.limit_text),
      ),
    );
    if (distinctLimits.size === 1) {
      const onlyLimit = distinctLimits.values().next().value;
      section.limitSummary = onlyLimit && onlyLimit !== "—" ? onlyLimit : null;
    } else if (distinctLimits.size > 1) {
      section.limitSummary = "多项限值";
    }
  }

  return sections;
}

function renderRulesTable(rules: RegulationRuleDetail[], showGroupColumn: boolean) {
  return (
    <table className="reg-detail-table">
      <thead>
        <tr>
          <th className="col-idx">序号</th>
          {showGroupColumn && <th className="col-group">管控组别</th>}
          <th className="col-cas">CAS 号</th>
          <th className="col-substance">物质名称</th>
          <th className="col-mode">管控模式</th>
          <th className="col-limit">限值 / 单位</th>
          <th className="col-scope">适用范围</th>
        </tr>
      </thead>
      <tbody>
        {rules.map((rule, idx) => (
          <tr key={rule.id}>
            <td className="col-idx">{String(idx + 1).padStart(3, "0")}</td>
            {showGroupColumn && (
              <td className="col-group" title={rule.group_name_zh ?? undefined}>
                {rule.group_name_zh ?? "—"}
              </td>
            )}
            <td className="col-cas">{rule.cas_no}</td>
            <td className="col-substance">{rule.substance_name ?? "—"}</td>
            <td className="col-mode">
              <span className="reg-mode-label">
                {formatRuleControlOrMode(rule.rule_mode, rule.control_type)}
              </span>
            </td>
            <td className="col-limit">
              {formatLimit(
                rule.limit_value,
                rule.limit_unit,
                rule.rule_mode,
                rule.control_type,
                rule.limit_text,
              )}
            </td>
            <td className="col-scope">{rule.scope ?? "—"}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

export function RegulationDetailView({
  regulationId,
  onBack,
  initialDetail,
}: RegulationDetailViewProps) {
  const [detail, setDetail] = useState<RegulationDetailResponse | null>(initialDetail ?? null);
  const [groupCode, setGroupCode] = useState<string>("");
  const [ruleMode, setRuleMode] = useState<string>("");
  const [keyword, setKeyword] = useState<string>("");
  const [viewMode, setViewMode] = useState<DetailViewMode>("grouped");
  const [expandedKeys, setExpandedKeys] = useState<Record<string, boolean>>({});
  const [profileExpanded, setProfileExpanded] = useState<boolean>(false);
  const [loading, setLoading] = useState<boolean>(initialDetail === undefined);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [reloadTick, setReloadTick] = useState<number>(0);

  useEffect(() => {
    setGroupCode("");
    setRuleMode("");
    setKeyword("");
    setExpandedKeys({});
    setProfileExpanded(false);
  }, [regulationId]);

  useEffect(() => {
    if (
      initialDetail !== undefined &&
      reloadTick === 0 &&
      groupCode === "" &&
      ruleMode === "" &&
      keyword === ""
    ) {
      return;
    }

    let cancelled = false;
    setLoading(true);
    setErrorMessage(null);

    fetchRegulationDetail({
      regulationId,
      groupCode: groupCode || null,
      ruleMode: ruleMode || null,
      keyword,
    })
      .then((res) => {
        if (!cancelled) {
          setDetail(res);
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setErrorMessage(err instanceof Error ? err.message : String(err));
        }
      })
      .finally(() => {
        if (!cancelled) {
          setLoading(false);
        }
      });

    return () => {
      cancelled = true;
    };
  }, [regulationId, groupCode, ruleMode, keyword, reloadTick, initialDetail]);

  const sections = useMemo(
    () => groupRulesByCategory(detail?.rules ?? []),
    [detail?.rules],
  );

  const profile = detail?.regulation.profile ?? null;
  const factSlots = useMemo(() => {
    if (!detail) return [];
    const items: Array<{ label: string; value: string }> = [
      { label: "标准号", value: detail.regulation.version },
    ];
    if (profile?.authority?.trim()) {
      items.push({ label: "主管机构", value: profile.authority.trim() });
    }
    if (profile?.effective_date?.trim()) {
      items.push({ label: "实施时间", value: profile.effective_date.trim() });
    }
    if (profile?.source_ref?.trim()) {
      items.push({ label: "依据文件", value: profile.source_ref.trim() });
    }
    return items.filter((item) => item.value.length > 0);
  }, [detail, profile]);

  const profileRows = useMemo(
    () =>
      PROFILE_ROWS.map((item) => ({
        key: item.key,
        label: item.label,
        emphasis: Boolean(item.emphasis),
        value: profile?.[item.key]?.trim() ?? "",
      })).filter((item) => item.value.length > 0),
    [profile],
  );

  const hasProfileDetails = profileRows.length > 0;
  const hasActiveFilter =
    groupCode !== "" || ruleMode !== "" || keyword.trim().length > 0;

  const allExpanded =
    sections.length > 0 && sections.every((section) => Boolean(expandedKeys[section.key]));
  const anyExpanded = sections.some((section) => Boolean(expandedKeys[section.key]));

  const handleReset = () => {
    setGroupCode("");
    setRuleMode("");
    setKeyword("");
  };

  const handleToggleGroup = (key: string) => {
    if (hasActiveFilter) {
      return;
    }
    setExpandedKeys((prev) => ({
      ...prev,
      [key]: !prev[key],
    }));
  };

  const handleExpandAll = () => {
    const next: Record<string, boolean> = {};
    for (const section of sections) {
      next[section.key] = true;
    }
    setExpandedKeys(next);
  };

  const handleCollapseAll = () => {
    setExpandedKeys({});
  };

  return (
    <section className="reg-detail" aria-label="法律法规管控清单">
      <div className="reg-detail-topbar">
        <button type="button" className="reg-back-btn" onClick={onBack}>
          <ArrowLeft size={15} strokeWidth={1.75} aria-hidden="true" />
          <span>返回</span>
        </button>

        {detail && (
          <div className="reg-detail-meta-strip">
            <span className="reg-meta-item">
              {detail.groups.length} 组 · {detail.regulation.rule_count} 条
            </span>
            <span className="reg-meta-item" title={detail.regulation.updated_at}>
              {formatUpdatedDate(detail.regulation.updated_at)}
            </span>
          </div>
        )}
      </div>

      {detail && (
        <div className="reg-detail-headcard" data-profile-open={profileExpanded ? "true" : "false"}>
          <div className="reg-profile-head">
            <div className="reg-profile-title-row">
              <h2 className="reg-detail-title">{detail.regulation.name_zh}</h2>
              {profile?.status && (
                <span className="reg-head-status">{profile.status}</span>
              )}
              <span className="reg-head-flag">{detail.regulation.country_region}</span>
              <span className="reg-head-flag">{detail.regulation.industry}</span>
            </div>
            {hasProfileDetails && (
              <button
                type="button"
                className="reg-profile-toggle"
                aria-expanded={profileExpanded}
                onClick={() => setProfileExpanded((prev) => !prev)}
              >
                <span>{profileExpanded ? "收起" : "详情"}</span>
                <ChevronDown
                  className="reg-profile-toggle-icon"
                  size={14}
                  strokeWidth={1.75}
                  aria-hidden="true"
                />
              </button>
            )}
          </div>

          {detail.regulation.name_en && (
            <div className="reg-profile-subtitle">{detail.regulation.name_en}</div>
          )}

          {factSlots.length > 0 && (
            <div className="reg-fact-strip">
              {factSlots.map((slot) => (
                <div key={slot.label} className="reg-fact-item">
                  <span className="reg-fact-label">{slot.label}</span>
                  <span className="reg-fact-value">{slot.value}</span>
                </div>
              ))}
            </div>
          )}

          {profileExpanded && hasProfileDetails && (
            <div className="reg-profile-rows">
              {profileRows.map((row) => (
                <div
                  key={row.key}
                  className="reg-profile-row"
                  data-emphasis={row.emphasis ? "true" : "false"}
                >
                  <span className="reg-profile-key">{row.label}</span>
                  <span className="reg-profile-val">{row.value}</span>
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      <div className="reg-detail-filters">
        <div className="reg-search-box">
          <Search className="reg-search-icon" size={15} strokeWidth={1.75} aria-hidden="true" />
          <input
            type="search"
            className="reg-search-input"
            value={keyword}
            onChange={(event) => setKeyword(event.target.value)}
            placeholder="搜索 CAS 号、物质名称、适用范围"
            aria-label="搜索管控清单"
          />
          {keyword.length > 0 && (
            <button
              type="button"
              className="reg-search-clear"
              aria-label="清空清单搜索"
              onClick={() => setKeyword("")}
            >
              <X size={14} strokeWidth={1.75} aria-hidden="true" />
            </button>
          )}
        </div>

        <label className="reg-select-field">
          <span>管控组别</span>
          <select
            className="reg-select-control"
            value={groupCode}
            onChange={(event) => setGroupCode(event.target.value)}
          >
            <option value="">全部组别</option>
            {(detail?.groups ?? []).map((group) => (
              <option key={group.code} value={group.code}>
                {group.name_zh}
              </option>
            ))}
          </select>
        </label>

        <label className="reg-select-field">
          <span>管控模式</span>
          <select
            className="reg-select-control"
            value={ruleMode}
            onChange={(event) => setRuleMode(event.target.value)}
          >
            <option value="">全部模式</option>
            {(detail?.rule_modes ?? []).map((mode) => (
              <option key={mode} value={mode}>
                {formatRuleMode(mode)}
              </option>
            ))}
          </select>
        </label>

        <div className="reg-toolbar-meta">
          <span className="reg-count-pill">
            {viewMode === "grouped"
              ? `${sections.length} 组 · ${detail?.rules.length ?? 0} 条`
              : `当前显示 ${detail?.rules.length ?? 0} 条`}
          </span>

          {viewMode === "grouped" && (
            <div className="reg-view-switch" role="group" aria-label="组别折叠控制">
              <button
                type="button"
                className="reg-view-btn"
                disabled={sections.length === 0 || hasActiveFilter || allExpanded}
                onClick={handleExpandAll}
              >
                全部展开
              </button>
              <button
                type="button"
                className="reg-view-btn"
                disabled={sections.length === 0 || hasActiveFilter || !anyExpanded}
                onClick={handleCollapseAll}
              >
                全部收起
              </button>
            </div>
          )}

          <div className="reg-view-switch" role="group" aria-label="视图模式切换">
            <button
              type="button"
              className="reg-view-btn"
              aria-pressed={viewMode === "grouped"}
              onClick={() => setViewMode("grouped")}
            >
              分组
            </button>
            <button
              type="button"
              className="reg-view-btn"
              aria-pressed={viewMode === "flat"}
              onClick={() => setViewMode("flat")}
            >
              平铺
            </button>
          </div>

          <button
            type="button"
            className="reg-reset-btn"
            disabled={!hasActiveFilter}
            onClick={handleReset}
          >
            <RotateCcw size={13} strokeWidth={1.75} aria-hidden="true" />
            <span>重置</span>
          </button>
        </div>
      </div>

      <div className={viewMode === "flat" ? "reg-detail-table-wrap" : "reg-group-scroll"}>
        {errorMessage ? (
          <div className="reg-state-box" role="alert">
            <span>{errorMessage}</span>
            <button
              type="button"
              className="reg-state-action"
              onClick={() => setReloadTick((n) => n + 1)}
            >
              重试
            </button>
          </div>
        ) : loading && !detail ? (
          <div className="reg-state-box" aria-live="polite">
            <span>加载管控清单中…</span>
          </div>
        ) : !detail || detail.rules.length === 0 ? (
          <div className="reg-state-box">
            <span>暂无匹配的管控条目</span>
            {hasActiveFilter && (
              <button type="button" className="reg-state-action" onClick={handleReset}>
                重置筛选
              </button>
            )}
          </div>
        ) : viewMode === "flat" ? (
          renderRulesTable(detail.rules, true)
        ) : (
          <div className="reg-group-list">
            {sections.map((section, idx) => {
              const isExpanded = hasActiveFilter || Boolean(expandedKeys[section.key]);
              const panelId = `reg-group-panel-${idx}`;
              return (
                <div
                  key={section.key}
                  className="reg-group-card"
                  data-expanded={isExpanded ? "true" : "false"}
                >
                  <button
                    type="button"
                    className="reg-group-trigger"
                    aria-expanded={isExpanded}
                    aria-controls={panelId}
                    title={section.code ? `${section.title} (${section.code})` : section.title}
                    onClick={() => handleToggleGroup(section.key)}
                  >
                    <ChevronRight
                      className="reg-group-chevron"
                      size={16}
                      strokeWidth={1.75}
                      aria-hidden="true"
                    />
                    <span className="reg-group-index">
                      {String(idx + 1).padStart(2, "0")}
                    </span>
                    <span className="reg-group-title">{section.title}</span>
                    <span className="reg-group-right">
                      {section.limitSummary && (
                        <span className="reg-group-limit">{section.limitSummary}</span>
                      )}
                      <span className="reg-group-count">{section.rules.length} 条</span>
                    </span>
                  </button>
                  {isExpanded && (
                    <div id={panelId} className="reg-group-panel">
                      {renderRulesTable(section.rules, false)}
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </div>
    </section>
  );
}
