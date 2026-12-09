import { useCallback, useEffect, useRef, useState } from "react";
import { renderAsync as renderDocxAsync } from "docx-preview";
import { Document, Packer, Paragraph, TextRun } from "docx";
import JSZip from "jszip";
import * as XLSX from "xlsx";
import {
  Edit3,
  ExternalLink,
  Maximize2,
  Plus,
  Save,
  SlidersHorizontal,
  Trash2,
  X,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import {
  base64ToUint8Array,
  readEnterpriseDocAttachmentBase64,
  uint8ArrayToBase64,
  updateEnterpriseDocAttachmentBase64,
  type EnterpriseDocAttachmentPayload,
  type EnterpriseDocRecord,
} from "../services/enterpriseDocs";
import { parseLegacyDocBytes, type LegacyDocBlock } from "../services/legacyDocParser";

export interface EnterpriseDocOfficeViewerProps {
  doc: EnterpriseDocRecord;
  submitting: boolean;
  onEditMeta: () => void;
  onDeleteDoc: () => void;
  onOpenExternal: () => void;
  onAttachmentSaved: (updated: EnterpriseDocRecord) => void;
}

type EffectiveKind = "pdf" | "docx" | "doc" | "excel" | "zip" | "text" | "other";

interface ZipEntryRow {
  path: string;
  size: number;
  dir: boolean;
}

const MIN_ZOOM = 50;
const MAX_ZOOM = 200;
const ZOOM_STEP = 10;

function formatBytes(size: number | null): string {
  if (!size || size <= 0) return "";
  if (size >= 1024 * 1024) return `${(size / (1024 * 1024)).toFixed(1)} MB`;
  if (size >= 1024) return `${Math.max(1, Math.round(size / 1024))} KB`;
  return `${size} B`;
}

function colIndexToLetter(idx: number): string {
  let n = idx + 1;
  let out = "";
  while (n > 0) {
    const rem = (n - 1) % 26;
    out = String.fromCharCode(65 + rem) + out;
    n = Math.floor((n - 1) / 26);
  }
  return out;
}

function clampZoom(val: number): number {
  return Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, Math.round(val)));
}

export function EnterpriseDocOfficeViewer({
  doc,
  submitting,
  onEditMeta,
  onDeleteDoc,
  onOpenExternal,
  onAttachmentSaved,
}: EnterpriseDocOfficeViewerProps) {
  const [payload, setPayload] = useState<EnterpriseDocAttachmentPayload | null>(null);
  const [loading, setLoading] = useState<boolean>(true);
  const [errorText, setErrorText] = useState<string | null>(null);
  const [saving, setSaving] = useState<boolean>(false);
  const [saveFeedback, setSaveFeedback] = useState<string | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<boolean>(false);

  // Zoom state (for Word, Excel, Text previews)
  const [zoomPct, setZoomPct] = useState<number>(100);

  // PDF Blob URL
  const [pdfUrl, setPdfUrl] = useState<string | null>(null);

  // DOCX preview & edit state (also handles converted legacy .doc)
  const docxHostRef = useRef<HTMLDivElement | null>(null);
  const docxWrapRef = useRef<HTMLDivElement | null>(null);
  const [docxEditMode, setDocxEditMode] = useState<boolean>(false);
  const [docxDraftText, setDocxDraftText] = useState<string>("");
  const [docxRenderTick, setDocxRenderTick] = useState<number>(0);

  // Excel multi-sheet state
  const [workbook, setWorkbook] = useState<XLSX.WorkBook | null>(null);
  const [sheetNames, setSheetNames] = useState<string[]>([]);
  const [activeSheet, setActiveSheet] = useState<string>("");
  const [sheetGrid, setSheetGrid] = useState<string[][]>([]);
  const [excelEditMode, setExcelEditMode] = useState<boolean>(false);
  const [excelDirty, setExcelDirty] = useState<boolean>(false);

  // ZIP entries state
  const [zipEntries, setZipEntries] = useState<ZipEntryRow[]>([]);

  // Legacy .doc parsed blocks (instant zero-process MS-DOC parser)
  const [legacyDocBlocks, setLegacyDocBlocks] = useState<LegacyDocBlock[]>([]);

  // Text preview/edit state
  const [textDraft, setTextDraft] = useState<string>("");
  const [textEditMode, setTextEditMode] = useState<boolean>(false);

  const kind: EffectiveKind = payload?.effective_format ?? "other";
  const isLegacyDoc = Boolean(doc.attachment_name?.toLowerCase().endsWith(".doc"));
  const canZoom =
    !loading &&
    (((kind === "docx" || kind === "doc") && !docxEditMode) ||
      kind === "excel" ||
      (kind === "text" && !textEditMode));

  const fitDocxWidth = useCallback(() => {
    const wrap = docxWrapRef.current;
    const host = docxHostRef.current;
    if (!wrap || !host) {
      setZoomPct(100);
      return;
    }
    const pageEl = host.querySelector("section.docx") as HTMLElement | null;
    if (!pageEl) {
      setZoomPct(100);
      return;
    }
    const pageWidth = pageEl.offsetWidth;
    const availWidth = Math.max(320, wrap.clientWidth - 40);
    if (pageWidth > 0) {
      const next = clampZoom((availWidth / pageWidth) * 100);
      setZoomPct(next);
    }
  }, []);

  // Load attachment bytes (with backend automatic .doc -> .docx / text conversion)
  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setErrorText(null);
    setSaveFeedback(null);
    setConfirmDelete(false);
    setDocxEditMode(false);
    setExcelEditMode(false);
    setExcelDirty(false);
    setTextEditMode(false);
    setZoomPct(100);

    if (!doc.attachment_name) {
      setPayload(null);
      setLoading(false);
      return;
    }

    readEnterpriseDocAttachmentBase64(doc.id)
      .then((res) => {
        if (!cancelled) {
          setPayload(res);
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setErrorText(err instanceof Error ? err.message : String(err));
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
  }, [doc.id, doc.attachment_name]);

  // Decode payload by effective format
  useEffect(() => {
    if (!payload) {
      setPdfUrl(null);
      setWorkbook(null);
      setSheetNames([]);
      setSheetGrid([]);
      setZipEntries([]);
      return;
    }

    const bytes = base64ToUint8Array(payload.content_base64);

    if (payload.effective_format === "pdf") {
      const blob = new Blob([bytes.buffer as ArrayBuffer], { type: "application/pdf" });
      const url = URL.createObjectURL(blob);
      setPdfUrl(url);
      return () => {
        URL.revokeObjectURL(url);
      };
    }

    if (payload.effective_format === "excel") {
      try {
        const wb = XLSX.read(bytes, { type: "array" });
        setWorkbook(wb);
        setSheetNames(wb.SheetNames);
        setActiveSheet(wb.SheetNames[0] ?? "");
      } catch (err: unknown) {
        setErrorText(`解析表格失败：${err instanceof Error ? err.message : String(err)}`);
      }
      return;
    }

    if (payload.effective_format === "zip") {
      let cancelled = false;
      JSZip.loadAsync(bytes)
        .then((zip) => {
          if (cancelled) return;
          const entries: ZipEntryRow[] = [];
          zip.forEach((relPath, entry) => {
            const internal = entry as unknown as { _data?: { uncompressedSize?: number } };
            entries.push({
              path: relPath,
              size: internal._data?.uncompressedSize ?? 0,
              dir: entry.dir,
            });
          });
          entries.sort((a, b) => a.path.localeCompare(b.path));
          setZipEntries(entries);
        })
        .catch((err: unknown) => {
          if (!cancelled) {
            setErrorText(`解析压缩包失败：${err instanceof Error ? err.message : String(err)}`);
          }
        });
      return () => {
        cancelled = true;
      };
    }

    if (payload.effective_format === "text") {
      setTextDraft(new TextDecoder("utf-8").decode(bytes));
      return;
    }

    if (payload.effective_format === "docx") {
      setDocxDraftText(doc.content_markdown);
      setLegacyDocBlocks([]);
      return;
    }

    if (payload.effective_format === "doc") {
      const parsed = parseLegacyDocBytes(bytes);
      setLegacyDocBlocks(parsed.blocks);
      setDocxDraftText(parsed.plainText || doc.content_markdown);
    }
  }, [payload, doc.content_markdown]);

  // Render DOCX (and converted .doc) with docx-preview + auto fit-width if wider than viewport
  useEffect(() => {
    if (kind !== "docx" || docxEditMode || !payload || !docxHostRef.current) {
      return;
    }
    const host = docxHostRef.current;
    host.innerHTML = "";
    const bytes = base64ToUint8Array(payload.content_base64);
    let cancelled = false;

    renderDocxAsync(bytes.buffer as ArrayBuffer, host, undefined, {
      inWrapper: false,
      ignoreWidth: false,
      ignoreHeight: true,
      breakPages: true,
      useBase64URL: true,
    })
      .then(() => {
        if (cancelled) return;
        requestAnimationFrame(() => {
          const wrap = docxWrapRef.current;
          const pageEl = host.querySelector("section.docx") as HTMLElement | null;
          if (wrap && pageEl && pageEl.offsetWidth > wrap.clientWidth - 36) {
            fitDocxWidth();
          }
        });
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setErrorText(`渲染排版失败：${err instanceof Error ? err.message : String(err)}`);
        }
      });

    return () => {
      cancelled = true;
    };
  }, [kind, docxEditMode, payload, docxRenderTick, fitDocxWidth]);

  // Populate active Excel sheet grid
  useEffect(() => {
    if (kind !== "excel" || !workbook || !activeSheet) {
      setSheetGrid([]);
      return;
    }
    const ws = workbook.Sheets[activeSheet];
    if (!ws) {
      setSheetGrid([]);
      return;
    }
    const rawRows = XLSX.utils.sheet_to_json<unknown[]>(ws, {
      header: 1,
      defval: "",
      blankrows: true,
    });
    const maxCols = Math.min(
      40,
      Math.max(1, ...rawRows.slice(0, 500).map((r) => (Array.isArray(r) ? r.length : 0))),
    );
    const normalized = rawRows.slice(0, 500).map((r) => {
      const arr = Array.isArray(r) ? r : [];
      const row: string[] = [];
      for (let c = 0; c < maxCols; c += 1) {
        const val = arr[c];
        row.push(val === null || val === undefined ? "" : String(val));
      }
      return row;
    });
    setSheetGrid(normalized);
  }, [kind, workbook, activeSheet]);

  const handleWheelZoom = (e: React.WheelEvent<HTMLDivElement>) => {
    if (!canZoom || !(e.ctrlKey || e.metaKey)) return;
    e.preventDefault();
    setZoomPct((prev) => clampZoom(prev + (e.deltaY < 0 ? ZOOM_STEP : -ZOOM_STEP)));
  };

  const handleCellChange = (rowIdx: number, colIdx: number, nextVal: string) => {
    setSheetGrid((prev) => {
      const copy = prev.map((r, idx) => (idx === rowIdx ? [...r] : r));
      if (copy[rowIdx]) {
        copy[rowIdx][colIdx] = nextVal;
      }
      return copy;
    });
    setExcelDirty(true);
  };

  const handleAddExcelRow = () => {
    setSheetGrid((prev) => {
      const colCount = prev[0]?.length ?? 6;
      return [...prev, Array.from({ length: colCount }, () => "")];
    });
    setExcelDirty(true);
  };

  const handleSaveExcel = async () => {
    if (!workbook || !activeSheet || saving) return;
    setSaving(true);
    setErrorText(null);
    setSaveFeedback(null);
    try {
      const updatedWs = XLSX.utils.aoa_to_sheet(sheetGrid);
      workbook.Sheets[activeSheet] = updatedWs;
      const outBase64 = XLSX.write(workbook, { bookType: "xlsx", type: "base64" });
      const targetName = doc.attachment_name?.toLowerCase().endsWith(".xls")
        ? doc.attachment_name.replace(/\.xls$/i, ".xlsx")
        : null;
      const updated = await updateEnterpriseDocAttachmentBase64({
        doc_id: doc.id,
        content_base64: outBase64,
        target_file_name: targetName,
      });
      setPayload((prev) =>
        prev
          ? {
              ...prev,
              file_name: updated.attachment_name ?? prev.file_name,
              content_base64: outBase64,
              size_bytes: updated.attachment_size_bytes ?? prev.size_bytes,
            }
          : prev,
      );
      setExcelDirty(false);
      setExcelEditMode(false);
      setSaveFeedback("已保存修改");
      onAttachmentSaved(updated);
    } catch (err: unknown) {
      setErrorText(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleSaveWordAsDocx = async (textToSave: string) => {
    if (saving) return;
    setSaving(true);
    setErrorText(null);
    setSaveFeedback(null);
    try {
      const paragraphs = textToSave
        .replace(/\r\n/g, "\n")
        .split("\n")
        .map(
          (line) =>
            new Paragraph({
              children: [new TextRun(line)],
            }),
        );
      const docxDoc = new Document({
        sections: [{ children: paragraphs }],
      });
      const blob = await Packer.toBlob(docxDoc);
      const buf = new Uint8Array(await blob.arrayBuffer());
      const outBase64 = uint8ArrayToBase64(buf);
      const targetName =
        isLegacyDoc && doc.attachment_name
          ? doc.attachment_name.replace(/\.doc$/i, ".docx")
          : null;
      const updated = await updateEnterpriseDocAttachmentBase64({
        doc_id: doc.id,
        content_base64: outBase64,
        content_markdown: textToSave,
        target_file_name: targetName,
      });
      setPayload({
        doc_id: doc.id,
        file_name: updated.attachment_name ?? doc.attachment_name ?? "document.docx",
        effective_format: "docx",
        converted_from_doc: false,
        mime_type: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        size_bytes: updated.attachment_size_bytes ?? buf.length,
        content_base64: outBase64,
      });
      setDocxEditMode(false);
      setTextEditMode(false);
      setDocxRenderTick((n) => n + 1);
      setSaveFeedback(targetName ? "已保存并升级为 .docx" : "已保存修改");
      onAttachmentSaved(updated);
    } catch (err: unknown) {
      setErrorText(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleSaveText = async () => {
    if (isLegacyDoc) {
      await handleSaveWordAsDocx(textDraft);
      return;
    }
    if (saving) return;
    setSaving(true);
    setErrorText(null);
    setSaveFeedback(null);
    try {
      const encoded = new TextEncoder().encode(textDraft);
      const outBase64 = uint8ArrayToBase64(encoded);
      const updated = await updateEnterpriseDocAttachmentBase64({
        doc_id: doc.id,
        content_base64: outBase64,
        content_markdown: textDraft,
      });
      setPayload((prev) =>
        prev
          ? {
              ...prev,
              content_base64: outBase64,
              size_bytes: updated.attachment_size_bytes ?? prev.size_bytes,
            }
          : prev,
      );
      setTextEditMode(false);
      setSaveFeedback("已保存修改");
      onAttachmentSaved(updated);
    } catch (err: unknown) {
      setErrorText(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  const sizeLabel = formatBytes(doc.attachment_size_bytes);
  const metaTooltip = [
    doc.attachment_name,
    doc.customer_or_market ? `适用：${doc.customer_or_market}` : "",
    doc.version ? `版本：${doc.version}` : "",
    doc.effective_date ? `日期：${doc.effective_date}` : "",
    `更新：${doc.updated_at}`,
  ]
    .filter(Boolean)
    .join(" | ");

  return (
    <div className="edoc-viewer-root">
      <div className="edoc-compact-bar">
        <div className="edoc-compact-title-group" title={metaTooltip}>
          <span className="edoc-item-cat">{doc.category}</span>
          <h3 className="edoc-compact-title">{doc.title}</h3>
          {sizeLabel && <span className="edoc-compact-size">{sizeLabel}</span>}
        </div>

        <div className="edoc-compact-actions">
          {canZoom && (
            <div className="edoc-zoom-group" role="group" aria-label="预览缩放">
              <button
                type="button"
                className="edoc-zoom-btn"
                title="缩小 (Ctrl+滚轮)"
                disabled={zoomPct <= MIN_ZOOM}
                onClick={() => setZoomPct((z) => clampZoom(z - ZOOM_STEP))}
              >
                <ZoomOut size={13} strokeWidth={1.75} aria-hidden="true" />
              </button>
              <button
                type="button"
                className="edoc-zoom-val"
                title="重置 100%"
                onClick={() => setZoomPct(100)}
              >
                {zoomPct}%
              </button>
              <button
                type="button"
                className="edoc-zoom-btn"
                title="放大 (Ctrl+滚轮)"
                disabled={zoomPct >= MAX_ZOOM}
                onClick={() => setZoomPct((z) => clampZoom(z + ZOOM_STEP))}
              >
                <ZoomIn size={13} strokeWidth={1.75} aria-hidden="true" />
              </button>
              {kind === "docx" && (
                <button
                  type="button"
                  className="edoc-zoom-btn"
                  title="适应宽度"
                  onClick={fitDocxWidth}
                >
                  <Maximize2 size={12} strokeWidth={1.75} aria-hidden="true" />
                </button>
              )}
            </div>
          )}

          {!loading && (kind === "docx" || kind === "doc") && (
            docxEditMode ? (
              <>
                <button
                  type="button"
                  className="cas-mini-btn"
                  disabled={saving}
                  onClick={() => setDocxEditMode(false)}
                >
                  取消
                </button>
                <button
                  type="button"
                  className="cas-primary-btn edoc-bar-btn"
                  disabled={saving}
                  onClick={() => void handleSaveWordAsDocx(docxDraftText)}
                >
                  <Save size={13} strokeWidth={1.75} aria-hidden="true" />
                  <span>{saving ? "保存中…" : "保存"}</span>
                </button>
              </>
            ) : (
              <button
                type="button"
                className="cas-secondary-btn edoc-bar-btn"
                onClick={() => {
                  const fallbackText =
                    docxDraftText.trim() || docxHostRef.current?.innerText?.trim() || "";
                  setDocxDraftText(fallbackText);
                  setDocxEditMode(true);
                }}
              >
                <Edit3 size={13} strokeWidth={1.75} aria-hidden="true" />
                <span>编辑</span>
              </button>
            )
          )}

          {!loading && kind === "excel" && (
            excelEditMode ? (
              <>
                <button
                  type="button"
                  className="cas-mini-btn"
                  disabled={saving}
                  onClick={handleAddExcelRow}
                >
                  <Plus size={12} strokeWidth={1.75} aria-hidden="true" />
                  <span>加行</span>
                </button>
                <button
                  type="button"
                  className="cas-mini-btn"
                  disabled={saving}
                  onClick={() => {
                    setExcelEditMode(false);
                    setExcelDirty(false);
                  }}
                >
                  取消
                </button>
                <button
                  type="button"
                  className="cas-primary-btn edoc-bar-btn"
                  disabled={saving || !excelDirty}
                  onClick={() => void handleSaveExcel()}
                >
                  <Save size={13} strokeWidth={1.75} aria-hidden="true" />
                  <span>{saving ? "保存中…" : "保存"}</span>
                </button>
              </>
            ) : (
              <button
                type="button"
                className="cas-secondary-btn edoc-bar-btn"
                onClick={() => setExcelEditMode(true)}
              >
                <Edit3 size={13} strokeWidth={1.75} aria-hidden="true" />
                <span>编辑</span>
              </button>
            )
          )}

          {!loading && kind === "text" && (
            textEditMode ? (
              <>
                <button
                  type="button"
                  className="cas-mini-btn"
                  disabled={saving}
                  onClick={() => setTextEditMode(false)}
                >
                  取消
                </button>
                <button
                  type="button"
                  className="cas-primary-btn edoc-bar-btn"
                  disabled={saving}
                  onClick={() => void handleSaveText()}
                >
                  <Save size={13} strokeWidth={1.75} aria-hidden="true" />
                  <span>{saving ? "保存中…" : "保存"}</span>
                </button>
              </>
            ) : (
              <button
                type="button"
                className="cas-secondary-btn edoc-bar-btn"
                onClick={() => setTextEditMode(true)}
              >
                <Edit3 size={13} strokeWidth={1.75} aria-hidden="true" />
                <span>编辑</span>
              </button>
            )
          )}

          <button
            type="button"
            className="cas-secondary-btn edoc-bar-btn"
            title="用本机默认软件打开原件"
            onClick={onOpenExternal}
          >
            <ExternalLink size={13} strokeWidth={1.75} aria-hidden="true" />
            <span>原件</span>
          </button>

          <button
            type="button"
            className="prj-icon-btn"
            title="编辑文档元信息"
            aria-label="编辑文档元信息"
            onClick={onEditMeta}
          >
            <SlidersHorizontal size={13} strokeWidth={1.75} aria-hidden="true" />
          </button>

          {confirmDelete ? (
            <>
              <button
                type="button"
                className="prj-danger-btn"
                disabled={submitting}
                onClick={onDeleteDoc}
              >
                确认删除
              </button>
              <button
                type="button"
                className="cas-mini-btn"
                onClick={() => setConfirmDelete(false)}
              >
                取消
              </button>
            </>
          ) : (
            <button
              type="button"
              className="prj-icon-btn"
              title="删除文档"
              aria-label="删除文档"
              onClick={() => setConfirmDelete(true)}
            >
              <Trash2 size={13} strokeWidth={1.75} aria-hidden="true" />
            </button>
          )}
        </div>
      </div>

      {saveFeedback && (
        <div className="edoc-banner edoc-banner-ok" role="status">
          <span>{saveFeedback}</span>
          <button
            type="button"
            className="edoc-banner-close"
            aria-label="关闭提示"
            onClick={() => setSaveFeedback(null)}
          >
            <X size={13} strokeWidth={1.75} aria-hidden="true" />
          </button>
        </div>
      )}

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

      {loading ? (
        <div className="edoc-viewer-state">正在加载预览…</div>
      ) : (
        <div className="edoc-viewer-stage" onWheel={handleWheelZoom}>
          {kind === "pdf" && pdfUrl && (
            <iframe
              src={pdfUrl}
              title={doc.attachment_name ?? doc.title}
              className="edoc-pdf-frame"
            />
          )}

          {kind === "doc" &&
            (docxEditMode ? (
              <textarea
                className="edoc-office-textarea"
                value={docxDraftText}
                onChange={(e) => setDocxDraftText(e.target.value)}
                placeholder="在此编辑 Word 文档正文…"
              />
            ) : (
              <div className="edoc-docx-canvas">
                <article className="edoc-doc-paper" style={{ zoom: `${zoomPct}%` }}>
                  {legacyDocBlocks.map((block, idx) =>
                    block.type === "paragraph" ? (
                      <p key={idx} className="edoc-doc-p">
                        {block.text}
                      </p>
                    ) : (
                      <table key={idx} className="edoc-doc-table">
                        <tbody>
                          {block.rows.map((row, rIdx) => (
                            <tr key={rIdx}>
                              {row.map((cell, cIdx) => (
                                <td key={cIdx}>{cell}</td>
                              ))}
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    ),
                  )}
                </article>
              </div>
            ))}

          {kind === "docx" &&
            (docxEditMode ? (
              <textarea
                className="edoc-office-textarea"
                value={docxDraftText}
                onChange={(e) => setDocxDraftText(e.target.value)}
                placeholder="在此编辑 Word 文档正文…"
              />
            ) : (
              <div className="edoc-docx-canvas" ref={docxWrapRef}>
                <div
                  className="edoc-docx-zoom-inner"
                  style={{ zoom: `${zoomPct}%` }}
                  ref={docxHostRef}
                />
              </div>
            ))}

          {kind === "excel" && (
            <div className="edoc-office-pane">
              {sheetNames.length > 1 && (
                <div className="edoc-sheet-strip" role="tablist" aria-label="Excel 工作表切换">
                  {sheetNames.map((name) => (
                    <button
                      key={name}
                      type="button"
                      role="tab"
                      aria-selected={activeSheet === name}
                      className="edoc-sheet-tab"
                      data-active={activeSheet === name ? "true" : "false"}
                      onClick={() => setActiveSheet(name)}
                    >
                      {name}
                    </button>
                  ))}
                </div>
              )}

              <div className="edoc-excel-wrap">
                {sheetGrid.length === 0 ? (
                  <div className="edoc-viewer-state">该工作表为空</div>
                ) : (
                  <table className="edoc-excel-table" style={{ zoom: `${zoomPct}%` }}>
                    <thead>
                      <tr>
                        <th className="edoc-excel-rowhead">#</th>
                        {(sheetGrid[0] ?? []).map((_, cIdx) => (
                          <th key={cIdx}>{colIndexToLetter(cIdx)}</th>
                        ))}
                      </tr>
                    </thead>
                    <tbody>
                      {sheetGrid.map((row, rIdx) => (
                        <tr key={rIdx}>
                          <td className="edoc-excel-rowhead">{rIdx + 1}</td>
                          {row.map((cell, cIdx) => (
                            <td key={cIdx}>
                              {excelEditMode ? (
                                <input
                                  type="text"
                                  className="edoc-excel-input"
                                  value={cell}
                                  onChange={(e) => handleCellChange(rIdx, cIdx, e.target.value)}
                                />
                              ) : (
                                <span className="edoc-excel-cell-text">{cell}</span>
                              )}
                            </td>
                          ))}
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
              </div>
            </div>
          )}

          {kind === "zip" && (
            <div className="edoc-zip-list">
              {zipEntries
                .filter((e) => !e.dir)
                .map((entry) => (
                  <div key={entry.path} className="edoc-zip-row">
                    <span className="edoc-zip-path">{entry.path}</span>
                    <span className="edoc-zip-size">{formatBytes(entry.size)}</span>
                  </div>
                ))}
            </div>
          )}

          {kind === "text" &&
            (textEditMode ? (
              <textarea
                className="edoc-office-textarea"
                value={textDraft}
                onChange={(e) => setTextDraft(e.target.value)}
              />
            ) : (
              <pre className="edoc-content-pre edoc-text-pad" style={{ zoom: `${zoomPct}%` }}>
                {textDraft}
              </pre>
            ))}

          {kind === "other" && (
            <div className="edoc-legacy-fallback">
              <p>当前格式暂不支持内嵌预览</p>
              <button type="button" className="cas-primary-btn" onClick={onOpenExternal}>
                <ExternalLink size={13} strokeWidth={1.75} aria-hidden="true" />
                <span>打开原件</span>
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
