import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import {
  CheckCircle2,
  ClipboardPaste,
  FileUp,
  GripHorizontal,
  Plus,
  Search,
  Trash2,
  X,
} from "lucide-react";
import { base64ToUint8Array } from "../services/enterpriseDocs";
import { readLocalFilesForCasParse } from "../services/fileBridge";
import {
  resolveCasNames,
  validateCasInputs,
  type CasBatchValidation,
  type CasInputRow,
  type CasNameMetadata,
  type ConcentrationUnit,
  type ValidatedCasRow,
} from "../services/cas";
import {
  fetchRegulationCatalog,
  type RegulationFacets,
  type RegulationSummary,
} from "../services/regulations";
import {
  archiveProjectEvaluation,
  createProjectRecord,
  listProjectRecords,
  type ProjectCheckLaunchContext,
  type ProjectSummaryRecord,
} from "../services/projects";
import {
  generateComplianceReport,
  type ComplianceReport,
  type ScenarioProfile,
} from "../services/report";
import { ComplianceReportView } from "./ComplianceReportView";
import { SubstanceNameCell } from "./SubstanceNameCell";
import {
  parseCasBatchText,
  toCasInputRowsFromBatch,
  type ParsedCasBatchRow,
} from "../utils/casBatchParser";
import {
  parseMultipleSdsFiles,
  type ParsedSdsBatchFilesResult,
} from "../utils/sdsFileParser";
import { isWebOnlyMode } from "../utils/runtimeMode";

export interface CasCheckViewProps {
  initialRegulations?: RegulationSummary[];
  initialFacets?: RegulationFacets;
  initialRows?: CasInputRow[];
  launchContext?: ProjectCheckLaunchContext | null;
  archiveEnabled?: boolean;
  readOnlyCatalog?: boolean;
  onToggleArchiveEnabled?: (enabled: boolean) => Promise<void> | void;
  workspaceLabel?: string;
  onClearLaunchContext?: () => void;
  onArchiveSuccess?: (projectId: string) => void;
  onJumpToRecords?: (projectId: string) => void;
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
  launchContext,
  archiveEnabled = true,
  readOnlyCatalog,
  onToggleArchiveEnabled,
  workspaceLabel,
  onClearLaunchContext,
  onArchiveSuccess,
  onJumpToRecords,
}: CasCheckViewProps) {
  const webMode = readOnlyCatalog ?? isWebOnlyMode();
  const nextRowSeqRef = useRef<number>(4);
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const casInputRefs = useRef<Record<string, HTMLInputElement | null>>({});
  const modalDialogRef = useRef<HTMLDivElement | null>(null);
  const dragStartRef = useRef<{
    mouseX: number;
    mouseY: number;
    originX: number;
    originY: number;
    minDx: number;
    maxDx: number;
    minDy: number;
    maxDy: number;
  } | null>(null);

  const [allRegulations, setAllRegulations] = useState<RegulationSummary[]>(
    initialRegulations ?? [],
  );
  const [facets, setFacets] = useState<RegulationFacets>(
    initialFacets ?? { countries: [], industries: [] },
  );
  const [regSearch, setRegSearch] = useState<string>("");
  const [countryFilter, setCountryFilter] = useState<string>("");
  const [industryFilter, setIndustryFilter] = useState<string>("");
  const [selectedRegIds, setSelectedRegIds] = useState<string[]>(() =>
    (initialRegulations ?? []).map((item) => item.id),
  );
  const [regsLoading, setRegsLoading] = useState<boolean>(
    initialRegulations === undefined,
  );
  const [pickerOpen, setPickerOpen] = useState<boolean>(false);
  const [dragOffset, setDragOffset] = useState<{ x: number; y: number }>({
    x: 0,
    y: 0,
  });
  const [isDragging, setIsDragging] = useState<boolean>(false);

  const [rows, setRows] = useState<CasInputRow[]>(() =>
    initialRows && initialRows.length > 0
      ? initialRows
      : [createEmptyRow(1), createEmptyRow(2), createEmptyRow(3)],
  );
  const [validation, setValidation] = useState<CasBatchValidation | null>(null);
  const [casNamesByCas, setCasNamesByCas] = useState<Record<string, CasNameMetadata>>({});
  const [activeStage, setActiveStage] = useState<"input" | "report">("input");
  const [reportData, setReportData] = useState<ComplianceReport | null>(null);
  const [reportLoading, setReportLoading] = useState<boolean>(false);
  const [reportError, setReportError] = useState<string | null>(null);
  const [availableProjects, setAvailableProjects] = useState<ProjectSummaryRecord[]>([]);
  const [boundProjectId, setBoundProjectId] = useState<string>(
    launchContext?.projectId ?? "",
  );
  const [boundModelCode, setBoundModelCode] = useState<string>(
    launchContext?.modelCode ?? "",
  );
  const [quickProjectOpen, setQuickProjectOpen] = useState<boolean>(false);
  const [quickProjectName, setQuickProjectName] = useState<string>("");
  const [autoArchivedInfo, setAutoArchivedInfo] = useState<{
    projectId: string;
    modelCode: string;
  } | null>(null);
  const [autoArchiveError, setAutoArchiveError] = useState<string | null>(null);
  const [batchOpen, setBatchOpen] = useState<boolean>(false);
  const [batchText, setBatchText] = useState<string>("");
  const [batchDefaultUnit, setBatchDefaultUnit] = useState<ConcentrationUnit>("%");
  const [batchShowSkipped, setBatchShowSkipped] = useState<boolean>(false);
  const [batchNotice, setBatchNotice] = useState<string | null>(null);
  const [fileDragging, setFileDragging] = useState<boolean>(false);
  const [fileParsing, setFileParsing] = useState<boolean>(false);
  const [pendingFileImport, setPendingFileImport] = useState<ParsedSdsBatchFilesResult | null>(
    null,
  );
  const [scenarioAudience, setScenarioAudience] = useState<string>("");
  const [scenarioSector, setScenarioSector] = useState<string>("");

  const activeScenarioProfile = useMemo<ScenarioProfile | null>(() => {
    if (!scenarioAudience && !scenarioSector) return null;

    const dimensions: Record<string, string[]> = {};
    switch (scenarioAudience) {
      case "industrial_b2b":
        dimensions.audience = ["industrial"];
        break;
      case "consumer_general":
        dimensions.audience = ["consumer"];
        break;
      case "consumer_skin":
        dimensions.audience = ["consumer"];
        dimensions.contact = ["skin_contact"];
        break;
      case "children_toy":
        dimensions.audience = ["consumer"];
        dimensions.contact = ["skin_contact", "food_or_mouth"];
        break;
      case "food_contact":
        dimensions.audience = ["consumer", "industrial"];
        dimensions.contact = ["food_or_mouth"];
        break;
      default:
        break;
    }

    if (scenarioSector) {
      if (scenarioSector === "adhesive_ink") {
        dimensions.sector = ["adhesive", "coating_ink"];
      } else if (scenarioSector === "polymer_plastic") {
        dimensions.sector = ["plastic_rubber", "polymer"];
      } else {
        dimensions.sector = [scenarioSector];
      }
    } else if (scenarioAudience === "children_toy") {
      dimensions.sector = ["consumer_toy"];
    }

    return {
      dimensions,
      closed_dimensions: ["contact"],
    };
  }, [scenarioAudience, scenarioSector]);

  const batchPreview = useMemo(
    () => parseCasBatchText(batchText, batchDefaultUnit),
    [batchText, batchDefaultUnit],
  );

  const loadProjects = useCallback(async () => {
    if (webMode) return;
    try {
      const list = await listProjectRecords();
      setAvailableProjects(list);
    } catch (err: unknown) {
      setReportError(err instanceof Error ? err.message : String(err));
    }
  }, [webMode]);

  useEffect(() => {
    if (!webMode) {
      void loadProjects();
    }
  }, [webMode, loadProjects]);

  useEffect(() => {
    if (!launchContext) return;
    setBoundProjectId(launchContext.projectId);
    setBoundModelCode(launchContext.modelCode);
    setActiveStage("input");
    setReportData(null);
    setAutoArchivedInfo(null);
    setAutoArchiveError(null);
    if (launchContext.initialRows && launchContext.initialRows.length > 0) {
      nextRowSeqRef.current = Math.max(
        nextRowSeqRef.current,
        launchContext.initialRows.length + 10,
      );
      setRows(launchContext.initialRows);
      setValidation(null);
      setReportError(null);
    }
    if (launchContext.preferredRegIds.length > 0 && allRegulations.length > 0) {
      const validSet = new Set(allRegulations.map((r) => r.id));
      const next = launchContext.preferredRegIds.filter((id) => validSet.has(id));
      if (next.length > 0) {
        setSelectedRegIds(next);
      }
    }
  }, [launchContext, allRegulations]);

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
          prev.length === 0 ? res.items.map((item) => item.id) : prev,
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

  useEffect(() => {
    const validCas = Array.from(
      new Set(
        (validation?.rows ?? [])
          .filter((r) => r.normalized_cas && r.subject_kind !== "UNDISCLOSED")
          .map((r) => r.normalized_cas)
          .filter((cas): cas is string => Boolean(cas)),
      ),
    );
    if (validCas.length === 0) {
      return;
    }

    let cancelled = false;
    resolveCasNames(validCas)
      .then((res) => {
        if (!cancelled && Object.keys(res).length > 0) {
          setCasNamesByCas((prev) => ({ ...prev, ...res }));
        }
      })
      .catch(() => {});

    return () => {
      cancelled = true;
    };
  }, [validation]);

  useEffect(() => {
    if (!pickerOpen) return;
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setIsDragging(false);
        dragStartRef.current = null;
        setPickerOpen(false);
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => {
      window.removeEventListener("keydown", handleKeyDown);
    };
  }, [pickerOpen]);

  useEffect(() => {
    if (!isDragging) return;
    const handleMouseMove = (event: MouseEvent) => {
      const start = dragStartRef.current;
      if (!start) return;
      const rawDx = event.clientX - start.mouseX;
      const rawDy = event.clientY - start.mouseY;
      const clampedDx = Math.min(start.maxDx, Math.max(start.minDx, rawDx));
      const clampedDy = Math.min(start.maxDy, Math.max(start.minDy, rawDy));
      setDragOffset({
        x: start.originX + clampedDx,
        y: start.originY + clampedDy,
      });
    };
    const handleMouseUp = () => {
      setIsDragging(false);
      dragStartRef.current = null;
    };
    window.addEventListener("mousemove", handleMouseMove);
    window.addEventListener("mouseup", handleMouseUp);
    return () => {
      window.removeEventListener("mousemove", handleMouseMove);
      window.removeEventListener("mouseup", handleMouseUp);
    };
  }, [isDragging]);

  const filteredRegulations = useMemo(() => {
    const keyword = regSearch.trim().toLowerCase();
    return allRegulations.filter((reg) => {
      if (countryFilter) {
        const tokens = reg.country_region.split(",").map((s) => s.trim());
        if (!tokens.includes(countryFilter)) return false;
      }
      if (industryFilter) {
        const tokens = reg.industry.split(",").map((s) => s.trim());
        if (!tokens.includes(industryFilter)) return false;
      }
      if (keyword) {
        const matched = [
          reg.name_zh,
          reg.name_en ?? "",
          reg.code,
          reg.country_region,
          reg.industry,
        ].some((field) => field.toLowerCase().includes(keyword));
        if (!matched) return false;
      }
      return true;
    });
  }, [allRegulations, countryFilter, industryFilter, regSearch]);

  const validationById = useMemo(() => {
    const map = new Map<string, ValidatedCasRow>();
    for (const item of validation?.rows ?? []) {
      map.set(item.row_id, item);
    }
    return map;
  }, [validation]);

  const handleToggleRegulation = (regId: string) => {
    setReportError(null);
    setSelectedRegIds((prev) =>
      prev.includes(regId) ? prev.filter((id) => id !== regId) : [...prev, regId],
    );
  };

  const handleSelectVisibleRegs = () => {
    setReportError(null);
    setSelectedRegIds((prev) => {
      const next = new Set(prev);
      for (const reg of filteredRegulations) {
        next.add(reg.id);
      }
      return Array.from(next);
    });
  };

  const handleClearSelectedRegs = () => {
    setReportError(null);
    setSelectedRegIds([]);
  };

  const updateRowField = (
    rowId: string,
    patch: Partial<Pick<CasInputRow, "cas_no" | "content_raw" | "unit" | "material_note">>,
  ) => {
    setReportError(null);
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
    setReportError(null);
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
    setReportError(null);
    setRows((prev) => {
      if (prev.length <= 1) {
        return [createEmptyRow(nextRowSeqRef.current++)];
      }
      return prev.filter((row) => row.row_id !== rowId);
    });
  };

  const handleRemoveEmptyRows = () => {
    setReportError(null);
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
    setReportError(null);
    setBatchNotice(null);
    setRows([createEmptyRow(nextRowSeqRef.current++)]);
  };

  const applyParsedBatchRows = useCallback(
    (mode: "replace" | "append", parsedRows: ParsedCasBatchRow[]) => {
      if (parsedRows.length === 0) return;
      setReportError(null);
      const startSeq = nextRowSeqRef.current;
      nextRowSeqRef.current += parsedRows.length;
      const incoming = toCasInputRowsFromBatch(parsedRows, startSeq);

      setRows((prev) => {
        if (mode === "replace") {
          return incoming;
        }
        const nonEmpty = prev.filter(
          (row) =>
            row.cas_no.trim().length > 0 ||
            (row.content_raw?.trim().length ?? 0) > 0 ||
            (row.material_note?.trim().length ?? 0) > 0,
        );
        return [...nonEmpty, ...incoming];
      });
    },
    [],
  );

  const buildFileImportNotice = (res: ParsedSdsBatchFilesResult, count: number): string => {
    const names = res.files.map((f) => f.fileName).join("、");
    const extras: string[] = [];
    if (res.totalFilteredNoiseCas > 0) {
      extras.push(`过滤 ${res.totalFilteredNoiseCas} 条非标号数字`);
    }
    if (res.scannedPdfFiles.length > 0) {
      extras.push(`疑似扫描版 PDF：${res.scannedPdfFiles.join("、")}`);
    }
    if (res.errors.length > 0) {
      extras.push(`部分文件跳过：${res.errors.join("；")}`);
    }
    return `已从 ${names} 识别并填入 ${count} 条有效 CAS` + (extras.length > 0 ? `（${extras.join("；")}）` : "");
  };

  const rowsHasExistingDataRef = useRef<boolean>(false);
  rowsHasExistingDataRef.current = rows.some(
    (row) =>
      row.cas_no.trim().length > 0 ||
      (row.content_raw?.trim().length ?? 0) > 0 ||
      (row.material_note?.trim().length ?? 0) > 0,
  );

  const ingestFileInputs = useCallback(
    async (
      filePayloads: Array<{ fileName: string; bytes: Uint8Array }>,
      preRejected: string[] = [],
    ) => {
      if (filePayloads.length === 0) {
        setFileParsing(false);
        if (preRejected.length > 0) {
          setReportError(`未导入任何支持的文件：${preRejected.join("；")}`);
        }
        return;
      }
      setFileParsing(true);
      setReportError(null);
      setBatchNotice(null);
      try {
        const res = await parseMultipleSdsFiles(filePayloads, batchDefaultUnit);
        if (preRejected.length > 0) {
          res.errors.unshift(...preRejected);
        }

        if (res.rows.length === 0) {
          const warnings = [
            ...res.files.map((f) => f.warning).filter((w): w is string => Boolean(w)),
            ...res.errors,
          ];
          setReportError(
            warnings.length > 0
              ? warnings.join("；")
              : "未从所选文件中识别出有效 CAS 号，请确认文件包含可选中文本或标准成分表",
          );
          return;
        }

        if (rowsHasExistingDataRef.current) {
          setPendingFileImport(res);
          return;
        }

        applyParsedBatchRows("replace", res.rows);
        setBatchNotice(buildFileImportNotice(res, res.rows.length));
      } catch (err: unknown) {
        setReportError(err instanceof Error ? err.message : String(err));
      } finally {
        setFileParsing(false);
      }
    },
    [applyParsedBatchRows, batchDefaultUnit],
  );

  const handleConfirmFileImportMode = (mode: "append" | "replace") => {
    if (!pendingFileImport) return;
    applyParsedBatchRows(mode, pendingFileImport.rows);
    setBatchNotice(buildFileImportNotice(pendingFileImport, pendingFileImport.rows.length));
    setPendingFileImport(null);
  };

  const fileParsingRef = useRef<boolean>(false);
  fileParsingRef.current = fileParsing;

  const handleSelectedFileList = async (fileList: FileList | null) => {
    if (!fileList || fileList.length === 0 || fileParsingRef.current) return;
    setFileParsing(true);
    try {
      const payloads = await Promise.all(
        Array.from(fileList).map(async (f) => ({
          fileName: f.name,
          bytes: new Uint8Array(await f.arrayBuffer()),
        })),
      );
      await ingestFileInputs(payloads);
    } catch (err: unknown) {
      setReportError(
        err instanceof Error ? `读取所选文件失败：${err.message}` : String(err),
      );
      setFileParsing(false);
    }
  };

  useEffect(() => {
    if (!isTauri() || activeStage !== "input") {
      setFileDragging(false);
      return;
    }
    let unlisten: (() => void) | null = null;
    let active = true;
    void getCurrentWebview()
      .onDragDropEvent(async (event) => {
        if (!active) return;
        const payload = event.payload;
        if (payload.type === "drop") {
          setFileDragging(false);
          if (fileParsingRef.current) return;
          const paths = payload.paths ?? [];
          if (paths.length === 0) return;
          setFileParsing(true);
          try {
            const loaded = await readLocalFilesForCasParse(paths);
            const payloads = loaded.files.map((f) => ({
              fileName: f.file_name,
              bytes: base64ToUint8Array(f.content_base64),
            }));
            await ingestFileInputs(payloads, loaded.rejected);
          } catch (err: unknown) {
            setReportError(err instanceof Error ? err.message : String(err));
            setFileParsing(false);
          }
          return;
        }
        setFileDragging(payload.type !== "leave");
      })
      .then((fn) => {
        if (active) {
          unlisten = fn;
        } else {
          fn();
        }
      })
      .catch(() => {
        // Non-webview environments gracefully skip native drag listener
      });
    return () => {
      active = false;
      unlisten?.();
    };
  }, [activeStage, ingestFileInputs]);

  const handleConfirmBatchImport = (mode: "replace" | "append") => {
    if (batchPreview.rows.length === 0) return;
    applyParsedBatchRows(mode, batchPreview.rows);
    const skippedCount = batchPreview.skippedLines.length;
    setBatchNotice(
      `已识别并填入 ${batchPreview.rows.length} 条 CAS 记录` +
        (skippedCount > 0 ? `（跳过 ${skippedCount} 行表头/非 CAS 文本）` : ""),
    );
    setBatchOpen(false);
    setBatchText("");
    setBatchShowSkipped(false);
  };

  const handleTableMultiLinePaste = (event: React.ClipboardEvent<HTMLTableSectionElement>) => {
    const pasted = event.clipboardData.getData("text");
    if (!pasted || (!pasted.includes("\n") && !pasted.includes("\t"))) {
      return;
    }
    const parsed = parseCasBatchText(pasted, batchDefaultUnit);
    if (parsed.rows.length === 0) {
      return;
    }
    event.preventDefault();
    const hasExistingContent = rows.some(
      (row) =>
        row.cas_no.trim().length > 0 ||
        (row.content_raw?.trim().length ?? 0) > 0 ||
        (row.material_note?.trim().length ?? 0) > 0,
    );
    applyParsedBatchRows(hasExistingContent ? "append" : "replace", parsed.rows);
    setBatchNotice(
      `已自动识别粘贴内容并填入 ${parsed.rows.length} 条 CAS 记录` +
        (parsed.detectedHeaderUnit ? `（继承表头单位 ${parsed.detectedHeaderUnit}）` : ""),
    );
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

  const validCount = validation?.valid_count ?? 0;
  const errorCount = validation?.error_count ?? 0;
  const duplicateCount = validation?.duplicate_count ?? 0;
  const qualCount = (validation?.rows ?? []).filter(
    (r) =>
      (r.status === "VALID" || r.status === "WARNING") &&
      r.assessment_mode === "QUALITATIVE",
  ).length;
  const quantCount = (validation?.rows ?? []).filter(
    (r) =>
      (r.status === "VALID" || r.status === "WARNING") &&
      r.assessment_mode === "QUANTITATIVE",
  ).length;
  const canOpenPicker = Boolean(validation?.can_run_check);
  const canConfirmCheck = canOpenPicker && selectedRegIds.length > 0;

  const openPicker = () => {
    setReportError(null);
    setDragOffset({ x: 0, y: 0 });
    setIsDragging(false);
    dragStartRef.current = null;
    setPickerOpen(true);
  };

  const closePicker = () => {
    setIsDragging(false);
    dragStartRef.current = null;
    setPickerOpen(false);
  };

  const handleModalHeaderMouseDown = (
    event: React.MouseEvent<HTMLDivElement>,
  ) => {
    if (event.button !== 0) return;
    const target = event.target as HTMLElement | null;
    if (target?.closest("button, a, input, select")) {
      return;
    }
    const dialogEl = modalDialogRef.current;
    if (!dialogEl) return;
    const rect = dialogEl.getBoundingClientRect();
    const safeMargin = 16;
    dragStartRef.current = {
      mouseX: event.clientX,
      mouseY: event.clientY,
      originX: dragOffset.x,
      originY: dragOffset.y,
      minDx: Math.min(0, safeMargin - rect.left),
      maxDx: Math.max(0, window.innerWidth - safeMargin - rect.right),
      minDy: Math.min(0, safeMargin - rect.top),
      maxDy: Math.max(0, window.innerHeight - safeMargin - rect.bottom),
    };
    setIsDragging(true);
    event.preventDefault();
  };

  const handleConfirmValidationReady = async () => {
    if (
      !validation ||
      !validation.can_run_check ||
      selectedRegIds.length === 0 ||
      reportLoading
    ) {
      return;
    }
    setReportError(null);
    setReportLoading(true);
    setAutoArchivedInfo(null);
    setAutoArchiveError(null);
    try {
      const report = await generateComplianceReport(rows, selectedRegIds, activeScenarioProfile);
      if (!webMode && archiveEnabled && activeBinding) {
        try {
          await archiveProjectEvaluation(
            activeBinding.projectId,
            activeBinding.modelCode,
            report,
            rows,
          );
          setAutoArchivedInfo({
            projectId: activeBinding.projectId,
            modelCode: activeBinding.modelCode,
          });
          void loadProjects();
          onArchiveSuccess?.(activeBinding.projectId);
        } catch (archiveErr) {
          setAutoArchiveError(
            archiveErr instanceof Error ? archiveErr.message : String(archiveErr),
          );
        }
      }
      setReportData(report);
      setActiveStage("report");
      closePicker();
    } catch (err) {
      const message =
        err instanceof Error ? err.message : String(err ?? "生成核查报告失败");
      setReportError(message);
    } finally {
      setReportLoading(false);
    }
  };

  const handleCatalogUpdated = (casNo: string, meta: CasNameMetadata) => {
    setCasNamesByCas((prev) => ({ ...prev, [casNo]: meta }));
    setReportData((prev) => {
      if (!prev) return prev;
      return {
        ...prev,
        input_rows: prev.input_rows.map((r) =>
          r.cas_no === casNo
            ? {
                ...r,
                substance_name_zh: meta.name_zh ?? r.substance_name_zh,
                substance_name_en: meta.name_en ?? r.substance_name_en,
                substance_aliases_zh: meta.aliases_zh ?? r.substance_aliases_zh,
                substance_name_source: meta.source,
              }
            : r,
        ),
        sections: prev.sections.map((sec) => ({
          ...sec,
          items: sec.items.map((item) =>
            item.cas_no === casNo
              ? {
                  ...item,
                  substance_name_zh: meta.name_zh ?? item.substance_name_zh,
                  substance_name_en: meta.name_en ?? item.substance_name_en,
                  substance_aliases_zh: meta.aliases_zh ?? item.substance_aliases_zh,
                  substance_name_source: meta.source,
                }
              : item,
          ),
        })),
      };
    });
  };

  const handleCreateQuickProject = async () => {
    const clean = quickProjectName.trim();
    if (!clean) return;
    try {
      const created = await createProjectRecord(clean, null);
      setQuickProjectName("");
      setQuickProjectOpen(false);
      await loadProjects();
      setBoundProjectId(created.id);
    } catch (err: unknown) {
      setReportError(err instanceof Error ? err.message : String(err));
    }
  };

  const boundProject = availableProjects.find((p) => p.id === boundProjectId) ?? null;
  const activeBinding =
    boundProjectId && boundModelCode.trim()
      ? {
          projectId: boundProjectId,
          projectName: boundProject?.name ?? launchContext?.projectName ?? "已选项目",
          customerName: boundProject?.customer_name ?? launchContext?.customerName ?? null,
          modelCode: boundModelCode.trim(),
        }
      : null;

  return (
    <section className="cas-check" aria-label="CAS输入与核查报告">
      {activeStage === "report" && reportData ? (
        <ComplianceReportView
          report={reportData}
          rawRows={rows}
          projectBinding={webMode ? null : activeBinding}
          availableProjects={webMode ? [] : availableProjects}
          archiveEnabled={webMode ? false : archiveEnabled}
          webMode={webMode}
          onToggleArchiveEnabled={onToggleArchiveEnabled}
          initialArchivedInfo={autoArchivedInfo}
          initialArchiveError={autoArchiveError}
          onProjectsChanged={() => void loadProjects()}
          onArchived={(projectId) => {
            void loadProjects();
            onArchiveSuccess?.(projectId);
          }}
          onJumpToRecords={onJumpToRecords}
          onBackToInput={() => setActiveStage("input")}
          onReselectRegulations={openPicker}
          onCatalogUpdated={handleCatalogUpdated}
        />
      ) : (
        <div
          className="cas-editor-panel"
          onDragOver={(e) => {
            if (!isTauri() && e.dataTransfer?.types?.includes("Files")) {
              e.preventDefault();
              setFileDragging(true);
            }
          }}
          onDragLeave={(e) => {
            if (!isTauri() && e.currentTarget === e.target) {
              setFileDragging(false);
            }
          }}
          onDrop={(e) => {
            if (!isTauri() && e.dataTransfer?.files?.length) {
              e.preventDefault();
              setFileDragging(false);
              void handleSelectedFileList(e.dataTransfer.files);
            }
          }}
        >
        <input
          ref={fileInputRef}
          type="file"
          multiple
          accept=".pdf,.xlsx,.xls,.csv,.tsv,.docx,.doc,.txt,.md"
          style={{ display: "none" }}
          onChange={(e) => {
            void handleSelectedFileList(e.target.files);
            e.target.value = "";
          }}
        />
        {fileDragging && (
          <div className="cas-drop-overlay" aria-live="polite">
            <FileUp size={28} strokeWidth={1.75} aria-hidden="true" />
            <strong>松开鼠标立即解析文件并提取 CAS 与含量</strong>
            <span>支持供应商 SDS (PDF) 与 Excel / Word / CSV 配方表</span>
          </div>
        )}
        {!webMode && (
        <div className="cas-bind-bar">
          <div className="cas-bind-fields">
            <label className="cas-bind-label">
              <span>归属项目</span>
              <select
                className="reg-select-control"
                value={boundProjectId}
                onChange={(e) => {
                  const val = e.target.value;
                  setBoundProjectId(val);
                  if (!val) {
                    onClearLaunchContext?.();
                  }
                }}
              >
                <option value="">临时检测（不归档）</option>
                {availableProjects.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.name}
                    {p.customer_name ? ` (${p.customer_name})` : ""}
                  </option>
                ))}
              </select>
            </label>

            {boundProjectId && (
              <label className="cas-bind-label">
                <span>配方 / 型号</span>
                <input
                  type="text"
                  className="prj-input cas-bind-model-input"
                  value={boundModelCode}
                  onChange={(e) => setBoundModelCode(e.target.value)}
                  placeholder="填写配方或型号编号"
                />
              </label>
            )}

            {quickProjectOpen ? (
              <span className="cas-bind-quick">
                <input
                  type="text"
                  className="prj-input cas-bind-model-input"
                  value={quickProjectName}
                  onChange={(e) => setQuickProjectName(e.target.value)}
                  placeholder="新项目名称"
                  aria-label="快速新建项目名称"
                />
                <button
                  type="button"
                  className="cas-mini-btn"
                  disabled={!quickProjectName.trim()}
                  onClick={() => void handleCreateQuickProject()}
                >
                  创建
                </button>
                <button
                  type="button"
                  className="cas-mini-btn"
                  onClick={() => setQuickProjectOpen(false)}
                >
                  取消
                </button>
              </span>
            ) : (
              <button
                type="button"
                className="cas-mini-btn"
                onClick={() => setQuickProjectOpen(true)}
              >
                + 新建项目
              </button>
            )}
          </div>
          <label className="cas-archive-toggle">
            <input
              type="checkbox"
              checked={archiveEnabled}
              onChange={(e) => void onToggleArchiveEnabled?.(e.target.checked)}
            />
            <span>检测后留档记录</span>
          </label>
          {!archiveEnabled ? (
            <span className="cas-bind-hint">
              已关闭留档：本次检测仅在当前视图展示，不写入本地数据库
            </span>
          ) : activeBinding ? (
            <span className="cas-bind-hint">
              检测后将自动完整留档至 {activeBinding.projectName}（型号：{activeBinding.modelCode}）
              {workspaceLabel ? `（${workspaceLabel}）` : ""}
            </span>
          ) : null}
        </div>
        )}

        <div className="cas-editor-toolbar">
          <div className="cas-editor-actions">
            <button
              type="button"
              className="cas-secondary-btn"
              onClick={() => handleAddRow(true)}
            >
              <Plus size={14} strokeWidth={1.75} aria-hidden="true" />
              <span>添加行</span>
            </button>
            <button
              type="button"
              className="cas-secondary-btn"
              onClick={() => {
                setBatchNotice(null);
                setBatchShowSkipped(false);
                setBatchOpen(true);
              }}
            >
              <ClipboardPaste size={14} strokeWidth={1.75} aria-hidden="true" />
              <span>批量识别</span>
            </button>
            <button
              type="button"
              className="cas-secondary-btn"
              disabled={fileParsing}
              title="支持直接拖拽或选择 PDF / Excel / Word / CSV 文件解析"
              onClick={() => fileInputRef.current?.click()}
            >
              <FileUp size={14} strokeWidth={1.75} aria-hidden="true" />
              <span>{fileParsing ? "解析文件中…" : "导入文件"}</span>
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
              清空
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
              disabled={!canOpenPicker}
              onClick={openPicker}
            >
              <span>下一步</span>
            </button>
          </div>
        </div>

        {batchNotice && (
          <div className="cas-paste-notice" role="status">
            <span>{batchNotice}</span>
            <button
              type="button"
              className="cas-modal-close"
              aria-label="关闭识别提示"
              onClick={() => setBatchNotice(null)}
            >
              <X size={13} strokeWidth={1.75} aria-hidden="true" />
            </button>
          </div>
        )}

        {reportError && (
          <div className="cas-error-notice" role="alert">
            {reportError}
          </div>
        )}

        <div className="cas-input-table-wrap">
          <table className="cas-input-table">
            <thead>
              <tr>
                <th className="cas-col-idx">序号</th>
                <th className="cas-col-cas">CAS 号</th>
                <th className="cas-col-val">含量</th>
                <th className="cas-col-unit">单位</th>
                <th className="cas-col-note">原料名</th>
                <th className="cas-col-zhname">中文名称</th>
                <th className="cas-col-status">状态</th>
                <th className="cas-col-basis">核算</th>
                <th className="cas-col-ops">操作</th>
              </tr>
            </thead>
            <tbody onPaste={handleTableMultiLinePaste}>
              {rows.map((row, idx) => {
                const validated = validationById.get(row.row_id);
                const status = validated?.status ?? "EMPTY";
                const statusLabel = validated?.status_label ?? "待输入";
                const casMeta = validated?.normalized_cas
                  ? casNamesByCas[validated.normalized_cas]
                  : undefined;
                const basisText = validated?.assessment_summary ?? "—";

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
                        placeholder={idx === 0 ? "7439-92-1" : undefined}
                        aria-label={`第 ${idx + 1} 行 CAS 号`}
                      />
                    </td>
                    <td className="cas-col-val">
                      <input
                        type="text"
                        className="cas-cell-input"
                        value={row.content_raw ?? ""}
                        onChange={(event) =>
                          updateRowField(row.row_id, {
                            content_raw: event.target.value || null,
                          })
                        }
                        onKeyDown={(event) => handleRowKeyDown(event, idx)}
                        placeholder={idx === 0 ? "1-5 或 >40" : undefined}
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
                        placeholder={idx === 0 ? "选填" : undefined}
                        aria-label={`第 ${idx + 1} 行备注`}
                      />
                    </td>
                    <td className="cas-col-zhname">
                      {validated?.subject_kind === "UNDISCLOSED" ? (
                        <span className="cas-muted-hint">未披露 CAS（报告将提示缺 CAS）</span>
                      ) : validated?.normalized_cas ? (
                        <SubstanceNameCell
                          casNo={validated.normalized_cas}
                          nameZh={casMeta?.name_zh ?? null}
                          nameEn={casMeta?.name_en ?? null}
                          aliasesZh={casMeta?.aliases_zh ?? null}
                          source={casMeta?.source ?? null}
                          readOnlyCatalog={webMode}
                          emptyText="—"
                          onCatalogUpdated={handleCatalogUpdated}
                        />
                      ) : (
                        <span className="cas-muted-hint">—</span>
                      )}
                    </td>
                    <td className="cas-col-status">
                      <span className="cas-status-line" data-status={status}>
                        {statusLabel}
                      </span>
                    </td>
                    <td className="cas-col-basis">
                      <span className="cas-basis-text" data-status={status}>
                        {basisText}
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
      )}

      {pickerOpen && (
        <div
          className="cas-modal-backdrop"
          role="presentation"
          onClick={(event) => {
            if (event.target === event.currentTarget) {
              closePicker();
            }
          }}
        >
          <div
            ref={modalDialogRef}
            className="cas-modal-dialog"
            role="dialog"
            aria-modal="true"
            aria-labelledby="cas-picker-modal-title"
            data-dragging={isDragging ? "true" : "false"}
            style={{
              transform: `translate(${dragOffset.x}px, ${dragOffset.y}px)`,
            }}
          >
            <div
              className="cas-modal-header"
              onMouseDown={handleModalHeaderMouseDown}
            >
              <div className="cas-modal-title-group">
                <GripHorizontal
                  size={15}
                  className="cas-modal-drag-icon"
                  strokeWidth={1.75}
                  aria-hidden="true"
                />
                <h2 id="cas-picker-modal-title" className="cas-section-title">
                  选择比对法规
                </h2>
                <span
                  className="cas-modal-submeta"
                  title={`查限值 ${qualCount} 项，判超标 ${quantCount} 项${
                    duplicateCount > 0 ? `，重复 ${duplicateCount} 项` : ""
                  }`}
                >
                  已选 {selectedRegIds.length}/{allRegulations.length} 部法规，待检 {validCount} 项
                </span>
              </div>
              <button
                type="button"
                className="cas-modal-close"
                aria-label="关闭选择比对法规弹窗"
                onClick={closePicker}
              >
                <X size={16} strokeWidth={1.75} aria-hidden="true" />
              </button>
            </div>

            <div className="cas-scenario-bar" aria-label="产品应用场景筛选（可选）">
              <label className="cas-bind-label">
                <span>适用对象</span>
                <select
                  className="reg-select-control"
                  value={scenarioAudience}
                  onChange={(e) => setScenarioAudience(e.target.value)}
                >
                  <option value="">不限（全量核查）</option>
                  <option value="industrial_b2b">工业 / 专业制造（B2B 非接触）</option>
                  <option value="consumer_general">普通消费品 / 零售成品（非直接接触）</option>
                  <option value="consumer_skin">贴肤接触消费品（家具 / 鞋服 / 穿戴）</option>
                  <option value="children_toy">儿童 / 玩具 / 婴童用品（可入口与贴肤）</option>
                  <option value="food_contact">食品接触材料 / 食品包装涂层</option>
                </select>
              </label>
              <label className="cas-bind-label">
                <span>产品领域</span>
                <select
                  className="reg-select-control"
                  value={scenarioSector}
                  onChange={(e) => setScenarioSector(e.target.value)}
                >
                  <option value="">不限领域</option>
                  <option value="coating_ink">涂料与水性材料</option>
                  <option value="adhesive_ink">胶粘剂与油墨</option>
                  <option value="consumer_toy">消费品与玩具</option>
                  <option value="polymer_plastic">高分子与塑胶</option>
                  <option value="electronics">电子电器</option>
                  <option value="textile_leather">纺织与皮革</option>
                  <option value="wood_water">木材防腐与水处理</option>
                </select>
              </label>
              {activeScenarioProfile && (
                <button
                  type="button"
                  className="cas-mini-btn"
                  onClick={() => {
                    setScenarioAudience("");
                    setScenarioSector("");
                  }}
                >
                  重置场景
                </button>
              )}
            </div>

            <div className="cas-modal-filters">
              <label className="reg-search-box cas-modal-search">
                <Search
                  size={14}
                  className="reg-search-icon"
                  strokeWidth={1.75}
                  aria-hidden="true"
                />
                <input
                  type="search"
                  className="reg-search-input cas-modal-search-input"
                  value={regSearch}
                  onChange={(event) => setRegSearch(event.target.value)}
                  placeholder="搜索法规名称或编号"
                  aria-label="搜索比对法规"
                />
                {regSearch && (
                  <button
                    type="button"
                    className="reg-search-clear"
                    aria-label="清空法规搜索"
                    onClick={() => setRegSearch("")}
                  >
                    <X size={13} strokeWidth={1.75} aria-hidden="true" />
                  </button>
                )}
              </label>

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

              <div className="cas-modal-filter-actions">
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

            <div className="cas-modal-body">
              <div className="cas-target-list">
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
                          {reg.country_region} / {reg.industry}
                        </span>
                      </label>
                    );
                  })
                )}
              </div>
            </div>

            {reportError && (
              <div className="cas-modal-error" role="alert">
                {reportError}
              </div>
            )}

            <div className="cas-modal-footer cas-modal-footer-end">
              <div className="cas-modal-footer-actions">
                <button
                  type="button"
                  className="cas-secondary-btn"
                  onClick={closePicker}
                >
                  取消
                </button>
                <button
                  type="button"
                  className="cas-primary-btn"
                  disabled={!canConfirmCheck || reportLoading}
                  onClick={() => void handleConfirmValidationReady()}
                >
                  <CheckCircle2 size={15} strokeWidth={1.75} aria-hidden="true" />
                  <span>{reportLoading ? "正在检测…" : "开始检测"}</span>
                </button>
              </div>
            </div>
          </div>
        </div>
      )}

      {batchOpen && (
        <div
          className="cas-modal-backdrop"
          role="presentation"
          onClick={(e) => {
            if (e.target === e.currentTarget) setBatchOpen(false);
          }}
        >
          <div
            className="cas-modal-dialog cas-paste-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="cas-batch-modal-title"
          >
            <div className="cas-modal-header">
              <h2 id="cas-batch-modal-title" className="cas-section-title">
                批量粘贴识别
              </h2>
              <button
                type="button"
                className="cas-modal-close"
                aria-label="关闭批量识别弹窗"
                onClick={() => setBatchOpen(false)}
              >
                <X size={16} strokeWidth={1.75} aria-hidden="true" />
              </button>
            </div>

            <div className="cas-paste-body">
              <div className="cas-paste-toolbar">
                <label className="cas-bind-label">
                  <span>缺省单位</span>
                  <select
                    className="reg-select-control"
                    value={batchDefaultUnit}
                    onChange={(e) => setBatchDefaultUnit(e.target.value as ConcentrationUnit)}
                    aria-label="未写单位时的缺省单位"
                  >
                    {CONCENTRATION_UNITS.map((unit) => (
                      <option key={unit} value={unit}>
                        {unit}
                      </option>
                    ))}
                  </select>
                </label>
                {batchPreview.detectedHeaderUnit && (
                  <span className="cas-bind-hint">
                    已自动识别表头单位：{batchPreview.detectedHeaderUnit}
                  </span>
                )}
                {batchText.trim().length > 0 && (
                  <button
                    type="button"
                    className="cas-mini-btn"
                    onClick={() => setBatchText("")}
                  >
                    清空文本
                  </button>
                )}
              </div>

              <textarea
                className="cas-paste-textarea"
                rows={7}
                value={batchText}
                onChange={(e) => setBatchText(e.target.value)}
                placeholder={"直接粘贴 Excel / MSDS 成分表或混排文本，例如：\n化学品名称\tCAS编号\t含量%（w/w）\n聚氨酯分散体\t9009-54-5\t30-40\n铅 7439-92-1 0.05-0.15%"}
                aria-label="批量粘贴 CAS 文本输入区"
              />

              <div className="cas-paste-summary">
                <span>已识别 {batchPreview.rows.length} 条</span>
                {batchPreview.skippedLines.length > 0 && (
                  <button
                    type="button"
                    className="cas-mini-btn"
                    onClick={() => setBatchShowSkipped((prev) => !prev)}
                  >
                    {batchShowSkipped ? "收起" : "查看"}已跳过 {batchPreview.skippedLines.length} 行
                  </button>
                )}
              </div>

              {batchShowSkipped && batchPreview.skippedLines.length > 0 && (
                <ul className="cas-paste-skipped">
                  {batchPreview.skippedLines.map((item) => (
                    <li key={`${item.line_number}-${item.text}`}>
                      第 {item.line_number} 行（{item.reason === "header" ? "表头" : "无 CAS"}）：
                      {item.text}
                    </li>
                  ))}
                </ul>
              )}

              {batchPreview.rows.length > 0 && (
                <div className="cas-paste-preview-wrap">
                  <table className="prj-table">
                    <thead>
                      <tr>
                        <th className="prj-col-cas">CAS 号</th>
                        <th className="prj-col-input">含量</th>
                        <th className="prj-col-worst">单位</th>
                        <th>原料名</th>
                      </tr>
                    </thead>
                    <tbody>
                      {batchPreview.rows.map((item, idx) => (
                        <tr key={`${item.source_line}-${item.cas_no}-${idx}`}>
                          <td className="cas-mono">{item.cas_no}</td>
                          <td className="cas-mono">{item.content_raw ?? "定性"}</td>
                          <td>{item.unit}</td>
                          <td>{item.material_note ?? "—"}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>

            <div className="cas-modal-footer cas-modal-footer-end">
              <div className="cas-modal-footer-actions">
                <button
                  type="button"
                  className="cas-secondary-btn"
                  onClick={() => setBatchOpen(false)}
                >
                  取消
                </button>
                <button
                  type="button"
                  className="cas-secondary-btn"
                  disabled={batchPreview.rows.length === 0}
                  onClick={() => handleConfirmBatchImport("append")}
                >
                  追加到末尾
                </button>
                <button
                  type="button"
                  className="cas-primary-btn"
                  disabled={batchPreview.rows.length === 0}
                  onClick={() => handleConfirmBatchImport("replace")}
                >
                  覆盖表格 ({batchPreview.rows.length})
                </button>
              </div>
            </div>
          </div>
        </div>
      )}
      {pendingFileImport && (
        <div
          className="cas-modal-backdrop"
          role="presentation"
          onClick={(event) => {
            if (event.target === event.currentTarget) {
              setPendingFileImport(null);
            }
          }}
        >
          <div
            className="cas-modal-dialog cas-modal-dialog-paste"
            role="dialog"
            aria-modal="true"
            aria-labelledby="cas-file-import-title"
          >
            <div className="cas-modal-header">
              <div className="cas-modal-title-wrap">
                <h2 id="cas-file-import-title" className="cas-modal-title">
                  文件识别确认（已提取 {pendingFileImport.rows.length} 条 CAS）
                </h2>
              </div>
              <button
                type="button"
                className="cas-modal-close"
                aria-label="关闭文件导入确认"
                onClick={() => setPendingFileImport(null)}
              >
                <X size={16} strokeWidth={1.75} aria-hidden="true" />
              </button>
            </div>

            <div className="cas-paste-body">
              <div className="cas-paste-summary">
                <span>
                  当前输入表已有配方行，请选择将「
                  {pendingFileImport.files.map((f) => f.fileName).join("、")}
                  」的解析结果追加到末尾或覆盖现有内容。
                </span>
              </div>
              <div className="cas-paste-preview-wrap">
                <table className="prj-table">
                  <thead>
                    <tr>
                      <th className="prj-col-cas">CAS 号</th>
                      <th className="prj-col-input">含量</th>
                      <th className="prj-col-worst">单位</th>
                      <th>原料名</th>
                    </tr>
                  </thead>
                  <tbody>
                    {pendingFileImport.rows.map((item, idx) => (
                      <tr key={`${item.source_line}-${item.cas_no}-${idx}`}>
                        <td className="cas-mono">{item.cas_no}</td>
                        <td className="cas-mono">{item.content_raw ?? "定性"}</td>
                        <td>{item.unit}</td>
                        <td>{item.material_note ?? "—"}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>

            <div className="cas-modal-footer cas-modal-footer-end">
              <div className="cas-modal-footer-actions">
                <button
                  type="button"
                  className="cas-secondary-btn"
                  onClick={() => setPendingFileImport(null)}
                >
                  取消
                </button>
                <button
                  type="button"
                  className="cas-secondary-btn"
                  onClick={() => handleConfirmFileImportMode("append")}
                >
                  追加到末尾
                </button>
                <button
                  type="button"
                  className="cas-primary-btn"
                  onClick={() => handleConfirmFileImportMode("replace")}
                >
                  覆盖当前表格 ({pendingFileImport.rows.length})
                </button>
              </div>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}
