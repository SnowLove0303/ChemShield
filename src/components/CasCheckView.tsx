import { useEffect, useMemo, useRef, useState } from "react";
import { CheckCircle2, Plus, Trash2 } from "lucide-react";
import {
  validateCasInputs,
  type CasBatchValidation,
  type CasInputRow,
  type ConcentrationUnit,
  type ValidatedCasRow,
} from "../services/cas";
import {
  fetchRegulationCatalog,
  type RegulationFacets,
  type RegulationSummary,
} from "../services/regulations";

export interface CasCheckViewProps {
  initialRegulations?: RegulationSummary[];
  initialFacets?: RegulationFacets;
  initialRows?: CasInputRow[];
}

const CONCENTRATION_UNITS: readonly ConcentrationUnit[] = ["%", "ppm", "mg/kg"];

function createEmptyRow(seq: number): CasInputRow {
  return {
    row_id: `cas-row-${seq}`,
    cas_no: "",
    content_raw: null,
    unit: "%",
    material_note: null,
  };
}

export function CasCheckView({
  initialRegulations,
  initialFacets,
  initialRows,
}: CasCheckViewProps) {
  const nextRowSeqRef = useRef<number>(4);
  const casInputRefs = useRef<Record<string, HTMLInputElement | null>>({});

  const [allRegulations, setAllRegulations] = useState<RegulationSummary[]>(
    initialRegulations ?? [],
  );
  const [facets, setFacets] = useState<RegulationFacets>(
    initialFacets ?? { countries: [], industries: [] },
  );
  const [countryFilter, setCountryFilter] = useState<string>("");
  const [industryFilter, setIndustryFilter] = useState<string>("");
  const [selectedRegIds, setSelectedRegIds] = useState<string[]>(() =>
    (initialRegulations ?? []).map((item) => item.id),
  );
  const [regsLoading, setRegsLoading] = useState<boolean>(
    initialRegulations === undefined,
  );

  const [rows, setRows] = useState<CasInputRow[]>(() =>
    initialRows && initialRows.length > 0
      ? initialRows
      : [createEmptyRow(1), createEmptyRow(2), createEmptyRow(3)],
  );
  const [validation, setValidation] = useState<CasBatchValidation | null>(null);
  const [readyNotice, setReadyNotice] = useState<string | null>(null);

  useEffect(() => {
    if (initialRegulations !== undefined) {
      return;
    }

    let cancelled = false;
    setRegsLoading(true);
    fetchRegulationCatalog({})
      .then((res) => {
        if (cancelled) return;
        setAllRegulations(res.items);
        setFacets(res.facets);
        setSelectedRegIds((prev) =>
          prev.length === 0 && res.items.length <= 5
            ? res.items.map((item) => item.id)
            : prev,
        );
      })
      .catch(() => {
        if (!cancelled) {
          setAllRegulations([]);
        }
      })
      .finally(() => {
        if (!cancelled) {
          setRegsLoading(false);
        }
      });

    return () => {
      cancelled = true;
    };
  }, [initialRegulations]);

  useEffect(() => {
    let cancelled = false;
    validateCasInputs(rows)
      .then((res) => {
        if (!cancelled) {
          setValidation(res);
        }
      })
      .catch(() => {
        if (!cancelled) {
          setValidation(null);
        }
      });

    return () => {
      cancelled = true;
    };
  }, [rows]);

  const filteredRegulations = useMemo(() => {
    return allRegulations.filter((reg) => {
      if (countryFilter) {
        const tokens = reg.country_region.split(",").map((s) => s.trim());
        if (!tokens.includes(countryFilter)) return false;
      }
      if (industryFilter) {
        const tokens = reg.industry.split(",").map((s) => s.trim());
        if (!tokens.includes(industryFilter)) return false;
      }
      return true;
    });
  }, [allRegulations, countryFilter, industryFilter]);

  const validationById = useMemo(() => {
    const map = new Map<string, ValidatedCasRow>();
    for (const item of validation?.rows ?? []) {
      map.set(item.row_id, item);
    }
    return map;
  }, [validation]);

  const handleToggleRegulation = (regId: string) => {
    setReadyNotice(null);
    setSelectedRegIds((prev) =>
      prev.includes(regId) ? prev.filter((id) => id !== regId) : [...prev, regId],
    );
  };

  const handleSelectVisibleRegs = () => {
    setReadyNotice(null);
    setSelectedRegIds((prev) => {
      const next = new Set(prev);
      for (const reg of filteredRegulations) {
        next.add(reg.id);
      }
      return Array.from(next);
    });
  };

  const handleClearSelectedRegs = () => {
    setReadyNotice(null);
    setSelectedRegIds([]);
  };

  const updateRowField = (
    rowId: string,
    patch: Partial<Pick<CasInputRow, "cas_no" | "content_raw" | "unit" | "material_note">>,
  ) => {
    setReadyNotice(null);
    setRows((prev) =>
      prev.map((row) => (row.row_id === rowId ? { ...row, ...patch } : row)),
    );
  };

  const handleCasBlur = (rowId: string) => {
    const validated = validationById.get(rowId);
    if (validated?.normalized_cas) {
      setRows((prev) =>
        prev.map((row) =>
          row.row_id === rowId && row.cas_no !== validated.normalized_cas
            ? { ...row, cas_no: validated.normalized_cas ?? row.cas_no }
            : row,
        ),
      );
    }
  };

  const handleAddRow = (focusNew = true) => {
    setReadyNotice(null);
    const seq = nextRowSeqRef.current++;
    const newRow = createEmptyRow(seq);
    setRows((prev) => [...prev, newRow]);
    if (focusNew) {
      window.setTimeout(() => {
        casInputRefs.current[newRow.row_id]?.focus();
      }, 0);
    }
  };

  const handleDeleteRow = (rowId: string) => {
    setReadyNotice(null);
    setRows((prev) => {
      if (prev.length <= 1) {
        return [createEmptyRow(nextRowSeqRef.current++)];
      }
      return prev.filter((row) => row.row_id !== rowId);
    });
  };

  const handleRemoveEmptyRows = () => {
    setReadyNotice(null);
    setRows((prev) => {
      const kept = prev.filter(
        (row) =>
          row.cas_no.trim().length > 0 ||
          (row.content_raw?.trim().length ?? 0) > 0 ||
          (row.material_note?.trim().length ?? 0) > 0,
      );
      return kept.length > 0 ? kept : [createEmptyRow(nextRowSeqRef.current++)];
    });
  };

  const handleClearAllRows = () => {
    setReadyNotice(null);
    setRows([createEmptyRow(nextRowSeqRef.current++)]);
  };

  const handleRowKeyDown = (
    event: React.KeyboardEvent<HTMLInputElement>,
    idx: number,
  ) => {
    if (event.key === "Enter" && idx === rows.length - 1) {
      event.preventDefault();
      handleAddRow(true);
    }
  };

  const handleConfirmValidationReady = () => {
    if (!validation || !validation.can_run_check || selectedRegIds.length === 0) {
      return;
    }
    const qualCount = validation.rows.filter(
      (r) => r.assessment_mode === "QUALITATIVE",
    ).length;
    const quantCount = validation.rows.filter(
      (r) => r.assessment_mode === "QUANTITATIVE",
    ).length;
    const dupText =
      validation.duplicate_count > 0
        ? `（含 ${validation.duplicate_count} 行重复提醒）`
        : "";
    setReadyNotice(
      `输入检测通过：共 ${validation.valid_count} 条有效 CAS（仅查限值 ${qualCount} 条 · 带含量判定 ${quantCount} 条）${dupText}，已选 ${selectedRegIds.length} 部比对法规，已就绪对接下一步「基础核查报告」。`,
    );
  };

  const validCount = validation?.valid_count ?? 0;
  const errorCount = validation?.error_count ?? 0;
  const duplicateCount = validation?.duplicate_count ?? 0;
  const canProceed = Boolean(validation?.can_run_check) && selectedRegIds.length > 0;

  return (
    <section className="cas-check" aria-label="CAS输入与核查报告">
      <div className="cas-target-panel">
        <div className="cas-target-head">
          <div className="cas-target-title-group">
            <h2 className="cas-section-title">比对法规（多选）</h2>
            <span className="cas-target-count">
              已选 {selectedRegIds.length} / {allRegulations.length} 部
            </span>
          </div>

          <div className="cas-target-actions">
            <label className="reg-select-field">
              <span>国家</span>
              <select
                className="reg-select-control"
                value={countryFilter}
                onChange={(event) => setCountryFilter(event.target.value)}
              >
                <option value="">全部国家</option>
                {facets.countries.map((country) => (
                  <option key={country} value={country}>
                    {country}
                  </option>
                ))}
              </select>
            </label>

            <label className="reg-select-field">
              <span>行业</span>
              <select
                className="reg-select-control"
                value={industryFilter}
                onChange={(event) => setIndustryFilter(event.target.value)}
              >
                <option value="">全部行业</option>
                {facets.industries.map((industry) => (
                  <option key={industry} value={industry}>
                    {industry}
                  </option>
                ))}
              </select>
            </label>

            <button
              type="button"
              className="cas-mini-btn"
              disabled={filteredRegulations.length === 0}
              onClick={handleSelectVisibleRegs}
            >
              全选当前
            </button>
            <button
              type="button"
              className="cas-mini-btn"
              disabled={selectedRegIds.length === 0}
              onClick={handleClearSelectedRegs}
            >
              清空选择
            </button>
          </div>
        </div>

        <div className="cas-target-grid">
          {regsLoading && allRegulations.length === 0 ? (
            <span className="cas-muted-hint">正在读取法规库…</span>
          ) : filteredRegulations.length === 0 ? (
            <span className="cas-muted-hint">当前筛选条件下暂无可选法规</span>
          ) : (
            filteredRegulations.map((reg) => {
              const checked = selectedRegIds.includes(reg.id);
              return (
                <label
                  key={reg.id}
                  className="cas-reg-option"
                  data-checked={checked ? "true" : "false"}
                >
                  <input
                    type="checkbox"
                    checked={checked}
                    onChange={() => handleToggleRegulation(reg.id)}
                  />
                  <span className="cas-reg-name" title={reg.name_zh}>
                    {reg.name_zh}
                  </span>
                  <span className="cas-reg-meta">
                    {reg.country_region} · {reg.industry}
                  </span>
                </label>
              );
            })
          )}
        </div>
      </div>

      <div className="cas-editor-panel">
        <div className="cas-editor-toolbar">
          <div className="cas-editor-actions">
            <button
              type="button"
              className="cas-secondary-btn"
              onClick={() => handleAddRow(true)}
            >
              <Plus size={14} strokeWidth={1.75} aria-hidden="true" />
              <span>添加一行</span>
            </button>
            <button
              type="button"
              className="cas-mini-btn"
              onClick={handleRemoveEmptyRows}
            >
              清理空行
            </button>
            <button
              type="button"
              className="cas-mini-btn"
              onClick={handleClearAllRows}
            >
              清空重填
            </button>
          </div>

          <div className="cas-editor-summary">
            <span className="cas-stat-item" data-tone="valid">
              有效 {validCount}
            </span>
            <span className="cas-stat-item" data-tone={duplicateCount > 0 ? "warn" : "muted"}>
              重复 {duplicateCount}
            </span>
            <span className="cas-stat-item" data-tone={errorCount > 0 ? "error" : "muted"}>
              异常 {errorCount}
            </span>
            <button
              type="button"
              className="cas-primary-btn"
              disabled={!canProceed}
              onClick={handleConfirmValidationReady}
            >
              <CheckCircle2 size={15} strokeWidth={1.75} aria-hidden="true" />
              <span>完成输入检测</span>
            </button>
          </div>
        </div>

        {readyNotice && (
          <div className="cas-ready-notice" role="status">
            {readyNotice}
          </div>
        )}

        <div className="cas-input-table-wrap">
          <table className="cas-input-table">
            <thead>
              <tr>
                <th className="cas-col-idx">序号</th>
                <th className="cas-col-cas">CAS 号 *</th>
                <th className="cas-col-val">含量（选填）</th>
                <th className="cas-col-unit">单位</th>
                <th className="cas-col-note">原料 / 备注（选填）</th>
                <th className="cas-col-status">输入检测状态</th>
                <th className="cas-col-ops">操作</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((row, idx) => {
                const validated = validationById.get(row.row_id);
                const status = validated?.status ?? "EMPTY";
                const statusText = validated?.messages.join("；") ?? "待输入 CAS 号";

                return (
                  <tr key={row.row_id} data-status={status}>
                    <td className="cas-col-idx">{String(idx + 1).padStart(2, "0")}</td>
                    <td className="cas-col-cas">
                      <input
                        ref={(el) => {
                          casInputRefs.current[row.row_id] = el;
                        }}
                        type="text"
                        className="cas-cell-input cas-mono-input"
                        value={row.cas_no}
                        onChange={(event) =>
                          updateRowField(row.row_id, { cas_no: event.target.value })
                        }
                        onBlur={() => handleCasBlur(row.row_id)}
                        onKeyDown={(event) => handleRowKeyDown(event, idx)}
                        placeholder="如 7439-92-1"
                        aria-label={`第 ${idx + 1} 行 CAS 号`}
                      />
                    </td>
                    <td className="cas-col-val">
                      <input
                        type="text"
                        inputMode="decimal"
                        className="cas-cell-input"
                        value={row.content_raw ?? ""}
                        onChange={(event) =>
                          updateRowField(row.row_id, {
                            content_raw: event.target.value || null,
                          })
                        }
                        onKeyDown={(event) => handleRowKeyDown(event, idx)}
                        placeholder="留空只查限值"
                        aria-label={`第 ${idx + 1} 行含量`}
                      />
                    </td>
                    <td className="cas-col-unit">
                      <select
                        className="cas-cell-select"
                        value={row.unit}
                        onChange={(event) =>
                          updateRowField(row.row_id, {
                            unit: event.target.value as ConcentrationUnit,
                          })
                        }
                        aria-label={`第 ${idx + 1} 行含量单位`}
                      >
                        {CONCENTRATION_UNITS.map((unit) => (
                          <option key={unit} value={unit}>
                            {unit}
                          </option>
                        ))}
                      </select>
                    </td>
                    <td className="cas-col-note">
                      <input
                        type="text"
                        className="cas-cell-input"
                        value={row.material_note ?? ""}
                        onChange={(event) =>
                          updateRowField(row.row_id, {
                            material_note: event.target.value || null,
                          })
                        }
                        onKeyDown={(event) => handleRowKeyDown(event, idx)}
                        placeholder="如 颜料 / 助剂"
                        aria-label={`第 ${idx + 1} 行备注`}
                      />
                    </td>
                    <td className="cas-col-status">
                      <span className="cas-status-line" data-status={status}>
                        <span className="cas-status-dot" aria-hidden="true" />
                        <span>{statusText}</span>
                      </span>
                    </td>
                    <td className="cas-col-ops">
                      <button
                        type="button"
                        className="cas-row-del"
                        aria-label={`删除第 ${idx + 1} 行`}
                        title="删除此行"
                        onClick={() => handleDeleteRow(row.row_id)}
                      >
                        <Trash2 size={14} strokeWidth={1.75} aria-hidden="true" />
                      </button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </div>
    </section>
  );
}
