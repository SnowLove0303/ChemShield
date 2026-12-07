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

const PROFILE_GRID_FIELDS: ReadonlyArray<{
  key: keyof Pick<
    RegulationProfile,
    "controlled_objects" | "core_requirements" | "exemption_rules" | "calculation_method"
  >;
  label: string;
}> = [
  { key: "controlled_objects", label: "管控对象与范围" },
  { key: "core_requirements", label: "核心判定基准" },
  { key: "exemption_rules", label: "豁免与例外机制" },
  { key: "calculation_method", label: "核算与检测口径" },
];

function buildProfileSubmeta(
  nameEn: string | null,
  version: string,
  profile: RegulationProfile | null,
): string {
  const parts = [nameEn, version, profile?.authority, profile?.effective_date]
    .map((item) => item?.trim() ?? "")
    .filter((item) => item.length > 0);
  return parts.join(" · ");
}

const RULE_MODE_LABELS: Record<string, string> = {
  BLACKLIST: "禁用/限量",
  GROUP_SUM: "分组加和",
  WHITELIST: "白名单许可",
  CONDITIONAL: "条件限制",
};

function formatRuleMode(mode: string): string {
  return RULE_MODE_LABELS[mode] ?? mode;
}

function formatLimit(limitValue: number | null, limitUnit: string): string {
  if (limitValue === null || limitValue === undefined) {
    return "—";
  }
  const numText = Number.isInteger(limitValue) ? String(limitValue) : String(limitValue);
  return `${numText} ${limitUnit}`;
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
      section.rules.map((r) => formatLimit(r.limit_value, r.limit_unit)),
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
          <th className="col-scope">适用范围 / 豁免说明</th>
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
              <span className="reg-mode-label">{formatRuleMode(rule.rule_mode)}</span>
            </td>
            <td className="col-limit">
              {formatLimit(rule.limit_value, rule.limit_unit)}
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
  const [profileExpanded, setProfileExpanded] = useState<boolean>(true);
  const [loading, setLoading] = useState<boolean>(initialDetail === undefined);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [reloadTick, setReloadTick] = useState<number>(0);

  useEffect(() => {
    setGroupCode("");
    setRuleMode("");
    setKeyword("");
    setExpandedKeys({});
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
  const profileGridEntries = useMemo(
    () =>
      PROFILE_GRID_FIELDS.map((field) => ({
        key: field.key,
        label: field.label,
        value: profile?.[field.key]?.trim() ?? "",
      })).filter((entry) => entry.value.length > 0),
    [profile],
  );
  const applicableScenarios = profile?.applicable_scenarios?.trim() ?? "";
  const sourceRef = profile?.source_ref?.trim() ?? "";
  const hasProfileDetails =
    applicableScenarios.length > 0 || profileGridEntries.length > 0 || sourceRef.length > 0;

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
          <span>返回法规库</span>
        </button>

        {detail && (
          <div className="reg-detail-meta-strip">
            <span className="reg-meta-item">编码：{detail.regulation.code}</span>
            <span className="reg-meta-item">国家：{detail.regulation.country_region}</span>
            <span className="reg-meta-item">行业：{detail.regulation.industry}</span>
            <span className="reg-meta-item">
              更新时间：{detail.regulation.updated_at}
            </span>
            <span className="reg-meta-item">
              管控组别：{detail.groups.length} 类
            </span>
            <span className="reg-meta-item reg-meta-strong">
              总条目：{detail.regulation.rule_count} 条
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
                <span className="reg-status-pill">{profile.status}</span>
              )}
            </div>
            {hasProfileDetails && (
              <button
                type="button"
                className="reg-profile-toggle"
                aria-expanded={profileExpanded}
                onClick={() => setProfileExpanded((prev) => !prev)}
              >
                <span>{profileExpanded ? "收起说明" : "展开说明"}</span>
                <ChevronDown
                  className="reg-profile-toggle-icon"
                  size={14}
                  strokeWidth={1.75}
                  aria-hidden="true"
                />
              </button>
            )}
          </div>
          <div className="reg-detail-version">
            {buildProfileSubmeta(
              detail.regulation.name_en,
              detail.regulation.version,
              profile,
            )}
          </div>
          {profileExpanded && hasProfileDetails && (
            <div className="reg-profile-body">
              {applicableScenarios.length > 0 && (
                <div className="reg-profile-scenario">
                  <span className="reg-profile-label">适用情形（何时适用）</span>
                  <span className="reg-profile-text">{applicableScenarios}</span>
                </div>
              )}
              {profileGridEntries.length > 0 && (
                <div className="reg-profile-grid">
                  {profileGridEntries.map((entry) => (
                    <div key={entry.key} className="reg-profile-item">
                      <span className="reg-profile-label">{entry.label}</span>
                      <span className="reg-profile-text">{entry.value}</span>
                    </div>
                  ))}
                </div>
              )}
              {sourceRef.length > 0 && (
                <div className="reg-profile-source">权威依据：{sourceRef}</div>
              )}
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
                    {section.code && <span className="reg-group-code">{section.code}</span>}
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
