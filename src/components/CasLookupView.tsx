import { useEffect, useMemo, useState } from "react";
import {
  ArrowRight,
  Check,
  Copy,
  Database,
  Globe,
  Search,
  X,
} from "lucide-react";
import {
  batchSearchCasByNames,
  cacheCasHitToLocalCatalog,
  lookupCasOnlineByName,
  searchCasByName,
  type BatchCasNameSearchItem,
  type CasNameSearchHit,
} from "../services/casLookup";
import type { CasInputRow } from "../services/cas";

export interface CasLookupViewProps {
  mode: "single" | "batch";
  onSendToComplianceCheck: (rows: CasInputRow[]) => void;
}

const QUICK_EXAMPLES = ["BCS", "KH-550", "NMP", "DMPA", "MIT", "聚氨酯", "三乙胺", "甲醛"];

export function CasLookupView({ mode, onSendToComplianceCheck }: CasLookupViewProps) {
  // Single search state
  const [query, setQuery] = useState<string>("");
  const [offlineHits, setOfflineHits] = useState<CasNameSearchHit[]>([]);
  const [onlineHits, setOnlineHits] = useState<CasNameSearchHit[]>([]);
  const [searchingOffline, setSearchingOffline] = useState<boolean>(false);
  const [searchingOnline, setSearchingOnline] = useState<boolean>(false);
  const [onlineAttempted, setOnlineAttempted] = useState<boolean>(false);
  const [errorText, setErrorText] = useState<string | null>(null);
  const [copiedCas, setCopiedCas] = useState<string | null>(null);
  const [cachedCasSet, setCachedCasSet] = useState<Record<string, boolean>>({});

  // Batch search state
  const [batchText, setBatchText] = useState<string>("");
  const [batchResults, setBatchResults] = useState<BatchCasNameSearchItem[]>([]);
  const [selectedBatchCas, setSelectedBatchCas] = useState<Record<number, string>>({});
  const [runningBatch, setRunningBatch] = useState<boolean>(false);

  useEffect(() => {
    if (mode !== "single") return;
    const trimmed = query.trim();
    setOnlineHits([]);
    setOnlineAttempted(false);
    setErrorText(null);
    if (!trimmed) {
      setOfflineHits([]);
      setSearchingOffline(false);
      return;
    }
    let cancelled = false;
    setSearchingOffline(true);
    const timer = window.setTimeout(() => {
      searchCasByName(trimmed, 30)
        .then((res) => {
          if (!cancelled) setOfflineHits(res);
        })
        .catch((err: unknown) => {
          if (!cancelled) setErrorText(err instanceof Error ? err.message : String(err));
        })
        .finally(() => {
          if (!cancelled) setSearchingOffline(false);
        });
    }, 120);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [query, mode]);

  const combinedHits = useMemo(() => {
    if (onlineHits.length === 0) return offlineHits;
    const seen = new Set(offlineHits.map((h) => h.cas_no));
    return [...offlineHits, ...onlineHits.filter((h) => !seen.has(h.cas_no))];
  }, [offlineHits, onlineHits]);

  const handleOnlineLookup = async () => {
    const trimmed = query.trim();
    if (!trimmed || searchingOnline) return;
    setSearchingOnline(true);
    setErrorText(null);
    try {
      const res = await lookupCasOnlineByName(trimmed);
      setOnlineHits(res);
      setOnlineAttempted(true);
    } catch (err: unknown) {
      setErrorText(err instanceof Error ? err.message : String(err));
    } finally {
      setSearchingOnline(false);
    }
  };

  const handleCopyCas = async (cas: string) => {
    try {
      await navigator.clipboard.writeText(cas);
      setCopiedCas(cas);
      window.setTimeout(() => {
        setCopiedCas((prev) => (prev === cas ? null : prev));
      }, 1500);
    } catch {
      // Clipboard may be unavailable in restricted contexts
    }
  };

  const handleCacheOnlineHit = async (hit: CasNameSearchHit) => {
    try {
      await cacheCasHitToLocalCatalog(hit);
      setCachedCasSet((prev) => ({ ...prev, [hit.cas_no]: true }));
    } catch (err: unknown) {
      setErrorText(err instanceof Error ? err.message : String(err));
    }
  };

  const handleSendSingleToCheck = (hit: CasNameSearchHit) => {
    onSendToComplianceCheck([
      {
        row_id: `lookup-row-1`,
        cas_no: hit.cas_no,
        content_raw: null,
        unit: "%",
        material_note: hit.name_zh ?? hit.name_en ?? null,
      },
    ]);
  };

  const handleRunBatch = async () => {
    const lines = batchText
      .replace(/\r\n/g, "\n")
      .split("\n")
      .map((l) => l.trim())
      .filter(Boolean);
    if (lines.length === 0 || runningBatch) return;
    setRunningBatch(true);
    setErrorText(null);
    try {
      const res = await batchSearchCasByNames(lines, 6);
      setBatchResults(res);
      const nextSelected: Record<number, string> = {};
      res.forEach((item, idx) => {
        if (item.hits[0]) {
          nextSelected[idx] = item.hits[0].cas_no;
        }
      });
      setSelectedBatchCas(nextSelected);
    } catch (err: unknown) {
      setErrorText(err instanceof Error ? err.message : String(err));
    } finally {
      setRunningBatch(false);
    }
  };

  const matchedBatchCount = useMemo(
    () => batchResults.filter((_, idx) => Boolean(selectedBatchCas[idx])).length,
    [batchResults, selectedBatchCas],
  );

  const handleSendBatchToCheck = () => {
    const rows: CasInputRow[] = [];
    const seen = new Set<string>();
    batchResults.forEach((item, idx) => {
      const cas = selectedBatchCas[idx];
      if (!cas || seen.has(cas)) return;
      seen.add(cas);
      rows.push({
        row_id: `lookup-batch-${rows.length + 1}`,
        cas_no: cas,
        content_raw: null,
        unit: "%",
        material_note: item.query,
      });
    });
    if (rows.length > 0) {
      onSendToComplianceCheck(rows);
    }
  };

  return (
    <div className="cas-lookup-shell">
      {errorText && (
        <div className="edoc-banner edoc-banner-err" role="alert">
          <span>{errorText}</span>
          <button
            type="button"
            className="edoc-banner-close"
            aria-label="关闭错误"
            onClick={() => setErrorText(null)}
          >
            <X size={13} strokeWidth={1.75} aria-hidden="true" />
          </button>
        </div>
      )}

      {mode === "single" ? (
        <>
          <div className="cas-lookup-bar">
            <label className="reg-search-box cas-lookup-search">
              <Search size={14} className="reg-search-icon" strokeWidth={1.75} aria-hidden="true" />
              <input
                type="search"
                className="reg-search-input"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" && offlineHits.length === 0 && query.trim()) {
                    void handleOnlineLookup();
                  }
                }}
                placeholder="输入中文名、英文名或行业缩写（如 BCS、KH-550、NMP、聚氨酯）"
                aria-label="名称查 CAS"
                autoFocus
              />
              {query && (
                <button
                  type="button"
                  className="reg-search-clear"
                  aria-label="清空"
                  onClick={() => setQuery("")}
                >
                  <X size={13} strokeWidth={1.75} aria-hidden="true" />
                </button>
              )}
            </label>

            <button
              type="button"
              className="cas-secondary-btn"
              disabled={!query.trim() || searchingOnline}
              onClick={() => void handleOnlineLookup()}
            >
              <Globe size={14} strokeWidth={1.75} aria-hidden="true" />
              <span>{searchingOnline ? "联网查询中…" : "联网查号"}</span>
            </button>

            <div className="cas-lookup-chips" aria-label="快捷示例">
              {QUICK_EXAMPLES.map((ex) => (
                <button
                  key={ex}
                  type="button"
                  className="edoc-cat-chip"
                  data-active={query.trim().toLowerCase() === ex.toLowerCase() ? "true" : "false"}
                  onClick={() => setQuery(ex)}
                >
                  {ex}
                </button>
              ))}
            </div>
          </div>

          <div className="cas-lookup-table-wrap">
            {!query.trim() ? (
              <div className="edoc-empty-main">
                <Search size={24} strokeWidth={1.5} aria-hidden="true" />
                <span>输入化学品名称或缩写即时反查 CAS</span>
              </div>
            ) : searchingOffline && combinedHits.length === 0 ? (
              <div className="edoc-empty-main">检索中…</div>
            ) : combinedHits.length === 0 ? (
              <div className="edoc-empty-main">
                <span>
                  {onlineAttempted
                    ? "本地名录与在线权威库均未查到匹配项"
                    : "本地名录未命中，可点击上方「联网查号」检索 PubChem / Wikidata"}
                </span>
              </div>
            ) : (
              <table className="cas-lookup-table">
                <thead>
                  <tr>
                    <th className="lk-col-cas">CAS 号</th>
                    <th className="lk-col-zh">中文名称</th>
                    <th className="lk-col-en">英文名称</th>
                    <th className="lk-col-alias">别名 / 缩写</th>
                    <th className="lk-col-reg">法规受控</th>
                    <th className="lk-col-ops">操作</th>
                  </tr>
                </thead>
                <tbody>
                  {combinedHits.map((hit) => {
                    const isOnline = hit.source === "PUBCHEM" || hit.source === "WIKIDATA";
                    const isCached = Boolean(cachedCasSet[hit.cas_no]);
                    return (
                      <tr key={hit.cas_no}>
                        <td className="lk-col-cas rpt-mono">
                          <span>{hit.cas_no}</span>
                          {isOnline && <span className="lk-src-tag">{hit.source}</span>}
                        </td>
                        <td className="lk-col-zh">{hit.name_zh ?? "—"}</td>
                        <td className="lk-col-en">{hit.name_en ?? "—"}</td>
                        <td className="lk-col-alias">{hit.aliases_zh ?? "—"}</td>
                        <td className="lk-col-reg">
                          {hit.controlled_reg_count > 0 ? (
                            <span
                              className="lk-reg-pill"
                              data-controlled="true"
                              title={hit.controlled_reg_names.join("、")}
                            >
                              受 {hit.controlled_reg_count} 部法规管控
                            </span>
                          ) : (
                            <span className="lk-reg-pill" data-controlled="false">
                              未受控
                            </span>
                          )}
                        </td>
                        <td className="lk-col-ops">
                          <div className="lk-ops-row">
                            <button
                              type="button"
                              className="cas-mini-btn"
                              onClick={() => void handleCopyCas(hit.cas_no)}
                            >
                              {copiedCas === hit.cas_no ? (
                                <Check size={12} strokeWidth={2} aria-hidden="true" />
                              ) : (
                                <Copy size={12} strokeWidth={1.75} aria-hidden="true" />
                              )}
                              <span>{copiedCas === hit.cas_no ? "已复制" : "复制"}</span>
                            </button>
                            {isOnline && (
                              <button
                                type="button"
                                className="cas-mini-btn"
                                disabled={isCached}
                                onClick={() => void handleCacheOnlineHit(hit)}
                              >
                                <Database size={12} strokeWidth={1.75} aria-hidden="true" />
                                <span>{isCached ? "已存库" : "存本地"}</span>
                              </button>
                            )}
                            <button
                              type="button"
                              className="cas-mini-btn lk-send-btn"
                              onClick={() => handleSendSingleToCheck(hit)}
                            >
                              <span>加入检测</span>
                              <ArrowRight size={12} strokeWidth={1.75} aria-hidden="true" />
                            </button>
                          </div>
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            )}
          </div>
        </>
      ) : (
        <div className="cas-lookup-batch-split">
          <div className="cas-lookup-batch-left">
            <div className="cas-lookup-batch-head">
              <span>每行输入一个化学品名称或缩写</span>
              <div className="lk-ops-row">
                <button
                  type="button"
                  className="cas-mini-btn"
                  disabled={!batchText}
                  onClick={() => {
                    setBatchText("");
                    setBatchResults([]);
                    setSelectedBatchCas({});
                  }}
                >
                  清空
                </button>
                <button
                  type="button"
                  className="cas-primary-btn edoc-bar-btn"
                  disabled={!batchText.trim() || runningBatch}
                  onClick={() => void handleRunBatch()}
                >
                  <Search size={13} strokeWidth={1.75} aria-hidden="true" />
                  <span>{runningBatch ? "反查中…" : "批量反查"}</span>
                </button>
              </div>
            </div>
            <textarea
              className="cas-lookup-batch-textarea"
              value={batchText}
              onChange={(e) => setBatchText(e.target.value)}
              placeholder={"例如：\n聚氨酯\n三乙胺\nBCS\nKH-550\nNMP"}
            />
          </div>

          <div className="cas-lookup-batch-right">
            <div className="cas-lookup-batch-head">
              <span>
                反查结果（匹配 {matchedBatchCount} / {batchResults.length}）
              </span>
              <button
                type="button"
                className="cas-primary-btn edoc-bar-btn"
                disabled={matchedBatchCount === 0}
                onClick={handleSendBatchToCheck}
              >
                <span>一键加入检测 ({matchedBatchCount})</span>
                <ArrowRight size={13} strokeWidth={1.75} aria-hidden="true" />
              </button>
            </div>
            <div className="cas-lookup-table-wrap">
              {batchResults.length === 0 ? (
                <div className="edoc-empty-main">粘贴名称列表后点击「批量反查」</div>
              ) : (
                <table className="cas-lookup-table">
                  <thead>
                    <tr>
                      <th>输入名称</th>
                      <th className="lk-col-cas">匹配 CAS</th>
                      <th>中文名称</th>
                      <th className="lk-col-reg">法规受控</th>
                    </tr>
                  </thead>
                  <tbody>
                    {batchResults.map((item, idx) => {
                      const activeCas = selectedBatchCas[idx] ?? "";
                      const activeHit = item.hits.find((h) => h.cas_no === activeCas) ?? item.hits[0];
                      return (
                        <tr key={`${item.query}-${idx}`}>
                          <td>{item.query}</td>
                          <td className="lk-col-cas">
                            {item.hits.length === 0 ? (
                              <span className="rpt-muted">未匹配</span>
                            ) : item.hits.length === 1 ? (
                              <span className="rpt-mono">{item.hits[0].cas_no}</span>
                            ) : (
                              <select
                                className="reg-select-control lk-candidate-select"
                                value={activeCas}
                                onChange={(e) =>
                                  setSelectedBatchCas((prev) => ({
                                    ...prev,
                                    [idx]: e.target.value,
                                  }))
                                }
                              >
                                {item.hits.map((h) => (
                                  <option key={h.cas_no} value={h.cas_no}>
                                    {h.cas_no} ({h.name_zh ?? h.name_en ?? ""})
                                  </option>
                                ))}
                              </select>
                            )}
                          </td>
                          <td>{activeHit?.name_zh ?? activeHit?.name_en ?? "—"}</td>
                          <td className="lk-col-reg">
                            {!activeHit ? (
                              "—"
                            ) : activeHit.controlled_reg_count > 0 ? (
                              <span
                                className="lk-reg-pill"
                                data-controlled="true"
                                title={activeHit.controlled_reg_names.join("、")}
                              >
                                受 {activeHit.controlled_reg_count} 部管控
                              </span>
                            ) : (
                              <span className="lk-reg-pill" data-controlled="false">
                                未受控
                              </span>
                            )}
                          </td>
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
