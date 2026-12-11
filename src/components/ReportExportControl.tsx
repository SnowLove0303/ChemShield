import { useEffect, useRef, useState } from "react";
import { ChevronDown, Download, FileSpreadsheet, FileText } from "lucide-react";
import { exportReportToExcel } from "../utils/reportExcelExporter";
import {
  getScopeLabel,
  type ReportExportDocument,
  type ReportExportScope,
} from "../utils/reportExportModel";
import { exportReportToPdf } from "../utils/reportPdfExporter";

export interface ReportExportControlProps {
  buildDocument: (scope: ReportExportScope) => ReportExportDocument;
  onExportSuccess?: (message: string) => void;
  onExportError?: (message: string) => void;
}

const SCOPE_OPTIONS: ReadonlyArray<{ value: ReportExportScope; label: string }> = [
  { value: "all", label: "全量明细" },
  { value: "controlled", label: "仅受控项" },
  { value: "issues", label: "仅警示/超标" },
];

export function ReportExportControl({
  buildDocument,
  onExportSuccess,
  onExportError,
}: ReportExportControlProps) {
  const [open, setOpen] = useState<boolean>(false);
  const [scope, setScope] = useState<ReportExportScope>("all");
  const [busyKind, setBusyKind] = useState<"xlsx" | "pdf" | null>(null);
  const wrapRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!open) return;
    const handleOutside = (event: MouseEvent) => {
      if (wrapRef.current && !wrapRef.current.contains(event.target as Node)) {
        setOpen(false);
      }
    };
    const handleKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setOpen(false);
      }
    };
    window.addEventListener("mousedown", handleOutside);
    window.addEventListener("keydown", handleKey);
    return () => {
      window.removeEventListener("mousedown", handleOutside);
      window.removeEventListener("keydown", handleKey);
    };
  }, [open]);

  const handleExport = async (kind: "xlsx" | "pdf") => {
    if (busyKind) return;
    setBusyKind(kind);
    try {
      const doc = buildDocument(scope);
      const saved =
        kind === "xlsx"
          ? await exportReportToExcel(doc)
          : await exportReportToPdf(doc);
      setOpen(false);
      if (!saved) {
        return;
      }
      if (saved === "PRINT_FALLBACK") {
        onExportSuccess?.(`已打开 PDF 打印预览（${getScopeLabel(scope)}）`);
      } else {
        onExportSuccess?.(`已导出 ${kind.toUpperCase()}（${getScopeLabel(scope)}）：${saved}`);
      }
    } catch (err: unknown) {
      const message = err instanceof Error ? err.message : String(err);
      onExportError?.(`导出失败：${message}`);
    } finally {
      setBusyKind(null);
    }
  };

  return (
    <div ref={wrapRef} className="rpt-export-wrap">
      <button
        type="button"
        className="cas-secondary-btn rpt-export-trigger"
        aria-expanded={open}
        aria-haspopup="menu"
        disabled={busyKind !== null}
        onClick={() => setOpen((prev) => !prev)}
      >
        <Download size={14} strokeWidth={1.75} aria-hidden="true" />
        <span>
          {busyKind === "xlsx"
            ? "正在生成 Excel…"
            : busyKind === "pdf"
              ? "正在生成 PDF…"
              : "导出报告"}
        </span>
        <ChevronDown size={13} strokeWidth={1.75} aria-hidden="true" />
      </button>

      {open && (
        <div className="rpt-export-menu" role="menu" aria-label="选择导出范围与格式">
          <div className="rpt-export-menu-label">导出内容范围</div>
          <div className="rpt-export-scope-row" role="group" aria-label="导出内容范围">
            {SCOPE_OPTIONS.map((opt) => (
              <button
                key={opt.value}
                type="button"
                className="rpt-seg-btn"
                aria-pressed={scope === opt.value}
                onClick={() => setScope(opt.value)}
              >
                {opt.label}
              </button>
            ))}
          </div>

          <div className="rpt-export-divider" />

          <button
            type="button"
            className="rpt-export-action"
            role="menuitem"
            disabled={busyKind !== null}
            onClick={() => void handleExport("xlsx")}
          >
            <FileSpreadsheet size={15} strokeWidth={1.75} aria-hidden="true" />
            <div className="rpt-export-action-text">
              <strong>导出 Excel 工作簿 (.xlsx)</strong>
              <span>含核查总览、按物质综合、按法规明细与警示表</span>
            </div>
          </button>

          <button
            type="button"
            className="rpt-export-action"
            role="menuitem"
            disabled={busyKind !== null}
            onClick={() => void handleExport("pdf")}
          >
            <FileText size={15} strokeWidth={1.75} aria-hidden="true" />
            <div className="rpt-export-action-text">
              <strong>导出 PDF 核查报告 (.pdf)</strong>
              <span>A4 横版排版、完整中文显示与分页表头</span>
            </div>
          </button>
        </div>
      )}
    </div>
  );
}
