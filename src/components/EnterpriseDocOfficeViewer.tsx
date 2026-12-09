import { useEffect, useMemo, useRef, useState } from "react";
import { renderAsync as renderDocxAsync } from "docx-preview";
import { Document, Packer, Paragraph, TextRun } from "docx";
import JSZip from "jszip";
import * as XLSX from "xlsx";
import { Edit3, ExternalLink, FileArchive, Plus, Save, X } from "lucide-react";
import {
  base64ToUint8Array,
  readEnterpriseDocAttachmentBase64,
  uint8ArrayToBase64,
  updateEnterpriseDocAttachmentBase64,
  type EnterpriseDocAttachmentPayload,
  type EnterpriseDocRecord,
} from "../services/enterpriseDocs";

export interface EnterpriseDocOfficeViewerProps {
  doc: EnterpriseDocRecord;
  onOpenExternal: () => void;
  onAttachmentSaved: (updated: EnterpriseDocRecord) => void;
}

type FileKind = "pdf" | "docx" | "excel" | "zip" | "text" | "legacy-doc" | "other";

interface ZipEntryRow {
  path: string;
  size: number;
  dir: boolean;
}

function detectFileKind(fileName: string | null): FileKind {
  if (!fileName) return "other";
  const ext = fileName.split(".").pop()?.toLowerCase() ?? "";
  if (ext === "pdf") return "pdf";
  if (ext === "docx") return "docx";
  if (ext === "xlsx" || ext === "xls" || ext === "csv") return "excel";
  if (ext === "zip") return "zip";
  if (ext === "doc") return "legacy-doc";
  if (ext === "md" || ext === "txt" || ext === "json" || ext === "tsv") return "text";
  return "other";
}

function formatBytes(size: number): string {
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

export function EnterpriseDocOfficeViewer({
  doc,
  onOpenExternal,
  onAttachmentSaved,
}: EnterpriseDocOfficeViewerProps) {
  const kind = useMemo(() => detectFileKind(doc.attachment_name), [doc.attachment_name]);

  const [payload, setPayload] = useState<EnterpriseDocAttachmentPayload | null>(null);
  const [loading, setLoading] = useState<boolean>(true);
  const [errorText, setErrorText] = useState<string | null>(null);
  const [saving, setSaving] = useState<boolean>(false);
  const [saveFeedback, setSaveFeedback] = useState<string | null>(null);

  // PDF Blob URL
  const [pdfUrl, setPdfUrl] = useState<string | null>(null);

  // DOCX preview & edit state
  const docxHostRef = useRef<HTMLDivElement | null>(null);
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

  // Text file preview/edit state
  const [textDraft, setTextDraft] = useState<string>("");
  const [textEditMode, setTextEditMode] = useState<boolean>(false);

  // Load raw attachment bytes whenever doc.id or doc.updated_at changes
  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setErrorText(null);
    setSaveFeedback(null);
    setDocxEditMode(false);
    setExcelEditMode(false);
    setExcelDirty(false);
    setTextEditMode(false);

    if (!doc.attachment_name || kind === "legacy-doc" || kind === "other") {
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
  }, [doc.id, doc.attachment_name, kind]);

  // Decode payload by file kind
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

    if (kind === "pdf") {
      const blob = new Blob([bytes.buffer as ArrayBuffer], { type: "application/pdf" });
      const url = URL.createObjectURL(blob);
      setPdfUrl(url);
      return () => {
        URL.revokeObjectURL(url);
      };
    }

    if (kind === "excel") {
      try {
        const wb = XLSX.read(bytes, { type: "array" });
        setWorkbook(wb);
        setSheetNames(wb.SheetNames);
        const first = wb.SheetNames[0] ?? "";
        setActiveSheet(first);
      } catch (err: unknown) {
        setErrorText(
          `解析 Excel 表格失败：${err instanceof Error ? err.message : String(err)}`,
        );
      }
      return;
    }

    if (kind === "zip") {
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
            setErrorText(
              `解析压缩包目录失败：${err instanceof Error ? err.message : String(err)}`,
            );
          }
        });
      return () => {
        cancelled = true;
      };
    }

    if (kind === "text") {
      const decoded = new TextDecoder("utf-8").decode(bytes);
      setTextDraft(decoded);
      return;
    }

    if (kind === "docx") {
      setDocxDraftText(doc.content_markdown);
    }
  }, [payload, kind, doc.content_markdown]);

  // Render DOCX with docx-preview when not in edit mode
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
    }).catch((err: unknown) => {
      if (!cancelled) {
        setErrorText(
          `渲染 Word 排版失败：${err instanceof Error ? err.message : String(err)}`,
        );
      }
    });

    return () => {
      cancelled = true;
    };
  }, [kind, docxEditMode, payload, docxRenderTick]);

  // Populate active Excel sheet grid (capped at 500 rows x 40 cols for instant smooth interaction)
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
      const updated = await updateEnterpriseDocAttachmentBase64({
        doc_id: doc.id,
        content_base64: outBase64,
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
      setExcelDirty(false);
      setExcelEditMode(false);
      setSaveFeedback("已保存修改并写回 Excel 原件");
      onAttachmentSaved(updated);
    } catch (err: unknown) {
      setErrorText(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleSaveDocx = async () => {
    if (saving) return;
    setSaving(true);
    setErrorText(null);
    setSaveFeedback(null);
    try {
      const paragraphs = docxDraftText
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
      const updated = await updateEnterpriseDocAttachmentBase64({
        doc_id: doc.id,
        content_base64: outBase64,
        content_markdown: docxDraftText,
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
      setDocxEditMode(false);
      setDocxRenderTick((n) => n + 1);
      setSaveFeedback("已保存修改并回写 .docx 原件");
      onAttachmentSaved(updated);
    } catch (err: unknown) {
      setErrorText(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleSaveText = async () => {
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
      setSaveFeedback("已保存并写回原文件");
      onAttachmentSaved(updated);
    } catch (err: unknown) {
      setErrorText(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  if (loading) {
    return <div className="edoc-viewer-state">正在加载文件预览…</div>;
  }

  return (
    <div className="edoc-viewer-root">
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

      {kind === "pdf" && pdfUrl && (
        <iframe
          src={pdfUrl}
          title={doc.attachment_name ?? doc.title}
          className="edoc-pdf-frame"
        />
      )}

      {kind === "docx" && (
        <div className="edoc-office-pane">
          <div className="edoc-office-bar">
            <span className="edoc-office-hint">
              {docxEditMode ? "编辑模式" : "Word 预览"}
            </span>
            <div className="edoc-office-actions">
              {docxEditMode ? (
                <>
                  <button
                    type="button"
                    className="cas-secondary-btn"
                    disabled={saving}
                    onClick={() => setDocxEditMode(false)}
                  >
                    取消
                  </button>
                  <button
                    type="button"
                    className="cas-primary-btn"
                    disabled={saving}
                    onClick={() => void handleSaveDocx()}
                  >
                    <Save size={13} strokeWidth={1.75} aria-hidden="true" />
                    <span>{saving ? "保存中…" : "保存回写 .docx"}</span>
                  </button>
                </>
              ) : (
                <button
                  type="button"
                  className="cas-secondary-btn"
                  onClick={() => {
                    const fallbackText =
                      docxDraftText.trim() || docxHostRef.current?.innerText?.trim() || "";
                    setDocxDraftText(fallbackText);
                    setDocxEditMode(true);
                  }}
                >
                  <Edit3 size={13} strokeWidth={1.75} aria-hidden="true" />
                  <span>在线编辑正文</span>
                </button>
              )}
            </div>
          </div>

          {docxEditMode ? (
            <textarea
              className="edoc-office-textarea"
              value={docxDraftText}
              onChange={(e) => setDocxDraftText(e.target.value)}
              placeholder="在此编辑 Word 文档正文内容…"
            />
          ) : (
            <div className="edoc-docx-canvas" ref={docxHostRef} />
          )}
        </div>
      )}

      {kind === "excel" && (
        <div className="edoc-office-pane">
          <div className="edoc-office-bar">
            <div className="edoc-sheet-tabs" role="tablist" aria-label="Excel 工作表切换">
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
            <div className="edoc-office-actions">
              {excelEditMode ? (
                <>
                  <button
                    type="button"
                    className="cas-mini-btn"
                    disabled={saving}
                    onClick={handleAddExcelRow}
                  >
                    <Plus size={12} strokeWidth={1.75} aria-hidden="true" />
                    <span>加一行</span>
                  </button>
                  <button
                    type="button"
                    className="cas-secondary-btn"
                    disabled={saving}
                    onClick={() => {
                      setExcelEditMode(false);
                      setExcelDirty(false);
                    }}
                  >
                    退出编辑
                  </button>
                  <button
                    type="button"
                    className="cas-primary-btn"
                    disabled={saving || !excelDirty}
                    onClick={() => void handleSaveExcel()}
                  >
                    <Save size={13} strokeWidth={1.75} aria-hidden="true" />
                    <span>{saving ? "保存中…" : "保存回写 .xlsx"}</span>
                  </button>
                </>
              ) : (
                <button
                  type="button"
                  className="cas-secondary-btn"
                  onClick={() => setExcelEditMode(true)}
                >
                  <Edit3 size={13} strokeWidth={1.75} aria-hidden="true" />
                  <span>编辑单元格</span>
                </button>
              )}
            </div>
          </div>

          <div className="edoc-excel-wrap">
            {sheetGrid.length === 0 ? (
              <div className="edoc-viewer-state">该工作表为空</div>
            ) : (
              <table className="edoc-excel-table">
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
        <div className="edoc-office-pane">
          <div className="edoc-office-bar">
            <span className="edoc-office-hint">
              <FileArchive size={13} strokeWidth={1.75} aria-hidden="true" /> 压缩包内容清单（共{" "}
              {zipEntries.filter((e) => !e.dir).length} 个文件）
            </span>
          </div>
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
        </div>
      )}

      {kind === "text" && (
        <div className="edoc-office-pane">
          <div className="edoc-office-bar">
            <span className="edoc-office-hint">文本原件预览与编辑</span>
            <div className="edoc-office-actions">
              {textEditMode ? (
                <>
                  <button
                    type="button"
                    className="cas-secondary-btn"
                    disabled={saving}
                    onClick={() => setTextEditMode(false)}
                  >
                    取消
                  </button>
                  <button
                    type="button"
                    className="cas-primary-btn"
                    disabled={saving}
                    onClick={() => void handleSaveText()}
                  >
                    <Save size={13} strokeWidth={1.75} aria-hidden="true" />
                    <span>{saving ? "保存中…" : "保存原件"}</span>
                  </button>
                </>
              ) : (
                <button
                  type="button"
                  className="cas-secondary-btn"
                  onClick={() => setTextEditMode(true)}
                >
                  <Edit3 size={13} strokeWidth={1.75} aria-hidden="true" />
                  <span>在线编辑</span>
                </button>
              )}
            </div>
          </div>
          {textEditMode ? (
            <textarea
              className="edoc-office-textarea"
              value={textDraft}
              onChange={(e) => setTextDraft(e.target.value)}
            />
          ) : (
            <pre className="edoc-content-pre edoc-text-pad">{textDraft}</pre>
          )}
        </div>
      )}

      {(kind === "legacy-doc" || kind === "other") && (
        <div className="edoc-legacy-fallback">
          <p>
            {kind === "legacy-doc"
              ? "旧版 .doc 格式请用本机 Word 打开"
              : "当前格式暂不支持内嵌预览"}
          </p>
          <button type="button" className="cas-primary-btn" onClick={onOpenExternal}>
            <ExternalLink size={13} strokeWidth={1.75} aria-hidden="true" />
            <span>用本机软件打开原件</span>
          </button>
        </div>
      )}
    </div>
  );
}
