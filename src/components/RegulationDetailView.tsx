import { useEffect, useState } from "react";
import { ArrowLeft, RotateCcw, Search, X } from "lucide-react";
import {
  fetchRegulationDetail,
  type RegulationDetailResponse,
} from "../services/regulations";

export interface RegulationDetailViewProps {
  regulationId: string;
  onBack: () => void;
  initialDetail?: RegulationDetailResponse;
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

export function RegulationDetailView({
  regulationId,
  onBack,
  initialDetail,
}: RegulationDetailViewProps) {
  const [detail, setDetail] = useState<RegulationDetailResponse | null>(initialDetail ?? null);
  const [groupCode, setGroupCode] = useState<string>("");
  const [ruleMode, setRuleMode] = useState<string>("");
  const [keyword, setKeyword] = useState<string>("");
  const [loading, setLoading] = useState<boolean>(initialDetail === undefined);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [reloadTick, setReloadTick] = useState<number>(0);

  useEffect(() => {
    setGroupCode("");
    setRuleMode("");
    setKeyword("");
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

  const hasActiveFilter =
    groupCode !== "" || ruleMode !== "" || keyword.trim().length > 0;

  const handleReset = () => {
    setGroupCode("");
    setRuleMode("");
    setKeyword("");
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
        <div className="reg-detail-headcard">
          <h2 className="reg-detail-title">{detail.regulation.name_zh}</h2>
          <div className="reg-detail-version" title={detail.regulation.version}>
            {detail.regulation.version}
          </div>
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
            当前显示 {detail?.rules.length ?? 0} 条
          </span>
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

      <div className="reg-detail-table-wrap">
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
        ) : (
          <table className="reg-detail-table">
            <thead>
              <tr>
                <th className="col-idx">序号</th>
                <th className="col-group">管控组别</th>
                <th className="col-cas">CAS 号</th>
                <th className="col-substance">物质名称</th>
                <th className="col-mode">管控模式</th>
                <th className="col-limit">限值 / 单位</th>
                <th className="col-scope">适用范围 / 豁免说明</th>
              </tr>
            </thead>
            <tbody>
              {detail.rules.map((rule, idx) => (
                <tr key={rule.id}>
                  <td className="col-idx">{String(idx + 1).padStart(3, "0")}</td>
                  <td className="col-group" title={rule.group_name_zh ?? undefined}>
                    {rule.group_name_zh ?? "—"}
                  </td>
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
        )}
      </div>
    </section>
  );
}
