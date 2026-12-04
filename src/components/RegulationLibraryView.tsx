import { useEffect, useState } from "react";
import { Globe, Layers, RotateCcw, Search, X } from "lucide-react";
import {
  fetchRegulationCatalog,
  type RegulationDetailResponse,
  type RegulationFacets,
  type RegulationSummary,
} from "../services/regulations";
import { RegulationDetailView } from "./RegulationDetailView";

export interface RegulationLibraryViewProps {
  initialItems?: RegulationSummary[];
  initialFacets?: RegulationFacets;
  initialActiveId?: string | null;
  initialDetail?: RegulationDetailResponse;
}

function formatIndustries(raw: string): string {
  return raw
    .split(",")
    .map((item) => item.trim())
    .filter(Boolean)
    .join(" · ");
}

function formatUpdatedDate(raw: string): string {
  const trimmed = raw.trim();
  if (trimmed.length >= 10) {
    return trimmed.slice(0, 10);
  }
  return trimmed || "—";
}

function formatIndex(index: number): string {
  return String(index + 1).padStart(2, "0");
}

export function RegulationLibraryView({
  initialItems,
  initialFacets,
  initialActiveId = null,
  initialDetail,
}: RegulationLibraryViewProps) {
  const [items, setItems] = useState<RegulationSummary[]>(initialItems ?? []);
  const [facets, setFacets] = useState<RegulationFacets>(
    initialFacets ?? { countries: [], industries: [] },
  );
  const [selectedCountry, setSelectedCountry] = useState<string | null>(null);
  const [selectedIndustry, setSelectedIndustry] = useState<string | null>(null);
  const [keyword, setKeyword] = useState<string>("");
  const [activeRegulationId, setActiveRegulationId] = useState<string | null>(initialActiveId);
  const [lastViewedId, setLastViewedId] = useState<string | null>(initialActiveId);
  const [loading, setLoading] = useState<boolean>(initialItems === undefined);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [reloadTick, setReloadTick] = useState<number>(0);

  useEffect(() => {
    if (
      initialItems !== undefined &&
      reloadTick === 0 &&
      !selectedCountry &&
      !selectedIndustry &&
      !keyword
    ) {
      return;
    }

    let cancelled = false;
    setLoading(true);
    setErrorMessage(null);

    fetchRegulationCatalog({
      country: selectedCountry,
      industry: selectedIndustry,
      keyword,
    })
      .then((res) => {
        if (cancelled) return;
        setItems(res.items);
        setFacets(res.facets);
      })
      .catch((err: unknown) => {
        if (cancelled) return;
        setErrorMessage(err instanceof Error ? err.message : String(err));
      })
      .finally(() => {
        if (!cancelled) {
          setLoading(false);
        }
      });

    return () => {
      cancelled = true;
    };
  }, [selectedCountry, selectedIndustry, keyword, reloadTick, initialItems]);

  if (activeRegulationId !== null) {
    return (
      <RegulationDetailView
        regulationId={activeRegulationId}
        initialDetail={initialDetail}
        onBack={() => {
          setActiveRegulationId(null);
          setReloadTick((n) => n + 1);
        }}
      />
    );
  }

  const hasActiveFilter =
    selectedCountry !== null || selectedIndustry !== null || keyword.trim().length > 0;

  const handleResetFilters = () => {
    setSelectedCountry(null);
    setSelectedIndustry(null);
    setKeyword("");
  };

  const handleOpenRegulation = (id: string) => {
    setLastViewedId(id);
    setActiveRegulationId(id);
  };

  return (
    <section className="reg-library" aria-label="法规库">
      <div className="reg-filter-panel">
        <div className="reg-toolbar">
          <div className="reg-search-box">
            <Search className="reg-search-icon" size={15} strokeWidth={1.75} aria-hidden="true" />
            <input
              type="search"
              className="reg-search-input"
              value={keyword}
              onChange={(event) => setKeyword(event.target.value)}
              placeholder="搜索法规名称或标准编号"
              aria-label="搜索法规"
            />
            {keyword.length > 0 && (
              <button
                type="button"
                className="reg-search-clear"
                aria-label="清空搜索"
                onClick={() => setKeyword("")}
              >
                <X size={14} strokeWidth={1.75} aria-hidden="true" />
              </button>
            )}
          </div>

          <div className="reg-facet-group" role="group" aria-label="国家或地区筛选">
            <span className="reg-facet-label">
              <Globe size={14} strokeWidth={1.75} aria-hidden="true" />
              <span>国家</span>
            </span>
            <button
              type="button"
              className="reg-filter-tab"
              aria-pressed={selectedCountry === null}
              onClick={() => setSelectedCountry(null)}
            >
              全部
            </button>
            {facets.countries.map((country) => (
              <button
                key={country}
                type="button"
                className="reg-filter-tab"
                aria-pressed={selectedCountry === country}
                onClick={() =>
                  setSelectedCountry((prev) => (prev === country ? null : country))
                }
              >
                {country}
              </button>
            ))}
          </div>

          <div className="reg-toolbar-meta">
            <span className="reg-count-pill">共 {items.length} 部</span>
            <button
              type="button"
              className="reg-reset-btn"
              disabled={!hasActiveFilter}
              onClick={handleResetFilters}
            >
              <RotateCcw size={13} strokeWidth={1.75} aria-hidden="true" />
              <span>重置</span>
            </button>
          </div>
        </div>

        <div className="reg-category-bar" role="group" aria-label="行业分类">
          <span className="reg-facet-label">
            <Layers size={14} strokeWidth={1.75} aria-hidden="true" />
            <span>行业分类</span>
          </span>
          <div className="reg-category-pills">
            <button
              type="button"
              className="reg-filter-tab"
              aria-pressed={selectedIndustry === null}
              onClick={() => setSelectedIndustry(null)}
            >
              全部
            </button>
            {facets.industries.map((industry) => (
              <button
                key={industry}
                type="button"
                className="reg-filter-tab"
                aria-pressed={selectedIndustry === industry}
                onClick={() =>
                  setSelectedIndustry((prev) => (prev === industry ? null : industry))
                }
              >
                {industry}
              </button>
            ))}
          </div>
        </div>
      </div>

      <div className="reg-list-panel">
        <div className="reg-list-header" aria-hidden="true">
          <span>序号</span>
          <span>法律法规名称</span>
          <span>国家</span>
          <span>行业</span>
          <span>更新时间</span>
          <span className="reg-align-right">总条目</span>
        </div>

        <div className="reg-list-scroll">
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
          ) : loading && items.length === 0 ? (
            <div className="reg-state-box" aria-live="polite">
              <span>加载中…</span>
            </div>
          ) : items.length === 0 ? (
            <div className="reg-state-box">
              <span>暂无匹配法规</span>
              {hasActiveFilter && (
                <button
                  type="button"
                  className="reg-state-action"
                  onClick={handleResetFilters}
                >
                  重置筛选
                </button>
              )}
            </div>
          ) : (
            <div className="reg-strip-list" role="listbox" aria-label="法律法规列表">
              {items.map((item, idx) => {
                const isSelected = lastViewedId === item.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    role="option"
                    aria-selected={isSelected}
                    className="reg-strip"
                    onClick={() => handleOpenRegulation(item.id)}
                  >
                    <span className="reg-col-index">{formatIndex(idx)}</span>
                    <span className="reg-col-name" title={`${item.name_zh} (${item.code})`}>
                      <span className="reg-name-main">{item.name_zh}</span>
                    </span>
                    <span className="reg-col-country">
                      <span className="reg-country-label">{item.country_region}</span>
                    </span>
                    <span className="reg-col-industry" title={item.industry}>
                      {formatIndustries(item.industry)}
                    </span>
                    <span className="reg-col-updated" title={`最后更新时间：${item.updated_at}`}>
                      {formatUpdatedDate(item.updated_at)}
                    </span>
                    <span className="reg-col-count reg-align-right">
                      <span className="reg-count-value">{item.rule_count} 条</span>
                    </span>
                  </button>
                );
              })}
            </div>
          )}
        </div>
      </div>
    </section>
  );
}
