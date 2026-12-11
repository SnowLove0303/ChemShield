import JSZip from "jszip";
import * as pdfjsLib from "pdfjs-dist/legacy/build/pdf.mjs";
import pdfWorkerUrl from "pdfjs-dist/legacy/build/pdf.worker.min.mjs?url";
import * as XLSX from "xlsx";
import { parseLegacyDocBytes } from "../services/legacyDocParser";
import type { ConcentrationUnit } from "../services/cas";
import {
  isUndisclosedCasToken,
  parseCasBatchText,
  type ParsedCasBatchRow,
} from "./casBatchParser";

if (typeof window !== "undefined" && !pdfjsLib.GlobalWorkerOptions.workerSrc) {
  pdfjsLib.GlobalWorkerOptions.workerSrc = pdfWorkerUrl;
}

export type SupportedSdsFileFormat =
  | "pdf"
  | "xlsx"
  | "xls"
  | "csv"
  | "docx"
  | "doc"
  | "text";

export interface PdfTextSpanLike {
  str: string;
  transform: number[];
  width?: number;
  height?: number;
}

export interface ParsedSdsSingleFileResult {
  fileName: string;
  format: SupportedSdsFileFormat;
  rows: ParsedCasBatchRow[];
  filteredNoiseCasCount: number;
  isLikelyScannedPdf: boolean;
  pageCount?: number;
  warning: string | null;
}

export interface ParsedSdsBatchFilesResult {
  rows: ParsedCasBatchRow[];
  files: ParsedSdsSingleFileResult[];
  errors: string[];
  totalFilteredNoiseCas: number;
  scannedPdfFiles: string[];
}

const OLE2_DOC_MAGIC = [0xd0, 0xcf, 0x11, 0xe0];
const ZIP_MAGIC = [0x50, 0x4b, 0x03, 0x04];
const PDF_MAGIC = [0x25, 0x50, 0x44, 0x46];

export function isValidCasCheckDigit(cas: string): boolean {
  const m = /^([1-9]\d{1,6})-(\d{2})-(\d)$/.exec(cas.trim());
  if (!m) return false;
  const digits = m[1] + m[2];
  const check = Number.parseInt(m[3], 10);
  let sum = 0;
  for (let i = 0; i < digits.length; i += 1) {
    const d = Number.parseInt(digits[digits.length - 1 - i], 10);
    sum += d * (i + 1);
  }
  return sum % 10 === check;
}

export function decodeTextBytesWithFallback(bytes: Uint8Array): string {
  // Strip UTF-8 BOM if present
  let view = bytes;
  if (bytes.length >= 3 && bytes[0] === 0xef && bytes[1] === 0xbb && bytes[2] === 0xbf) {
    view = bytes.subarray(3);
  }
  try {
    return new TextDecoder("utf-8", { fatal: true }).decode(view);
  } catch {
    try {
      return new TextDecoder("gb18030", { fatal: false }).decode(view);
    } catch {
      return new TextDecoder("latin1").decode(view);
    }
  }
}

const EXT_TO_FORMAT: Record<string, SupportedSdsFileFormat> = {
  pdf: "pdf",
  xlsx: "xlsx",
  xls: "xls",
  csv: "csv",
  docx: "docx",
  doc: "doc",
  tsv: "text",
  txt: "text",
  md: "text",
};

function hasMagicPrefix(bytes: Uint8Array | undefined, magic: readonly number[]): boolean {
  return Boolean(bytes && bytes.length >= magic.length && magic.every((b, idx) => bytes[idx] === b));
}

export function inferSdsFileFormat(
  fileName: string,
  bytes?: Uint8Array,
): SupportedSdsFileFormat | null {
  const ext = fileName.split(".").pop()?.toLowerCase() ?? "";
  if (hasMagicPrefix(bytes, PDF_MAGIC)) {
    return "pdf";
  }
  if (ext === "doc" && hasMagicPrefix(bytes, ZIP_MAGIC)) {
    return "docx";
  }
  if ((ext === "xls" || ext === "xlsx") && hasMagicPrefix(bytes, OLE2_DOC_MAGIC)) {
    return "xls";
  }
  return EXT_TO_FORMAT[ext] ?? null;
}

function escapeTabularCell(cell: unknown): string {
  const text = String(cell ?? "").replace(/\r\n/g, "\n").replace(/\r/g, "\n").trim();
  if (!text) return "";
  if (text.includes("\n") || text.includes("\t") || text.includes('"')) {
    return `"${text.replace(/"/g, '""')}"`;
  }
  return text;
}

function gridRowsToTabLines(grid: unknown[][]): string[] {
  const lines: string[] = [];
  for (const row of grid) {
    if (!Array.isArray(row)) continue;
    const formatted = row.map(escapeTabularCell);
    if (formatted.some((c) => c.length > 0)) {
      lines.push(formatted.join("\t"));
    }
  }
  return lines;
}

function extractWorkbookToBatchTexts(bytes: Uint8Array, isCsv: boolean): string[] {
  const wb = isCsv
    ? XLSX.read(decodeTextBytesWithFallback(bytes), { type: "string", raw: true })
    : XLSX.read(bytes, { type: "array" });

  const sheetTexts: string[] = [];
  for (const sheetName of wb.SheetNames) {
    const ws = wb.Sheets[sheetName];
    if (!ws) continue;
    const grid = XLSX.utils.sheet_to_json<unknown[]>(ws, {
      header: 1,
      raw: false,
      defval: "",
    });
    const lines = gridRowsToTabLines(grid);
    if (lines.length > 0) {
      sheetTexts.push(lines.join("\n"));
    }
  }
  return sheetTexts;
}

const DOCX_TEXT_TOKENS: Record<string, string> = {
  tab: " ",
  br: "\n",
};

function extractDocxXmlToText(xmlText: string): string {
  const parser = new DOMParser();
  const xml = parser.parseFromString(xmlText, "application/xml");
  const parserErrors = xml.getElementsByTagName("parsererror");
  if (parserErrors && parserErrors.length > 0) {
    throw new Error("Word 文档 XML 结构损坏，无法解析");
  }
  const lines: string[] = [];

  const getParagraphText = (pEl: Element): string => {
    const texts: string[] = [];
    const nodes = pEl.getElementsByTagName("*");
    for (let i = 0; i < nodes.length; i += 1) {
      const n = nodes[i];
      const local = n.localName;
      if (local === "t") {
        texts.push(n.textContent ?? "");
      } else if (local in DOCX_TEXT_TOKENS) {
        texts.push(DOCX_TEXT_TOKENS[local]);
      }
    }
    return texts.join("").trim();
  };

  const body = xml.getElementsByTagNameNS("*", "body")[0] ?? xml.documentElement;
  if (!body) return "";

  const walkCellParagraphs = (container: Element, out: string[]) => {
    for (const inner of Array.from(container.children)) {
      if (inner.localName === "p") {
        const pt = getParagraphText(inner);
        if (pt) out.push(pt);
        continue;
      }
      if (inner.localName === "tbl") {
        walkTable(inner);
        continue;
      }
      walkCellParagraphs(inner, out);
    }
  };

  const walkTable = (tbl: Element) => {
    const walkTableRows = (node: Element) => {
      for (const child of Array.from(node.children)) {
        if (child.localName === "tr") {
          const cells: string[] = [];
          for (const tc of Array.from(child.children)) {
            if (tc.localName !== "tc") continue;
            const pLines: string[] = [];
            walkCellParagraphs(tc, pLines);
            cells.push(escapeTabularCell(pLines.join("\n").trim()));
          }
          if (cells.some((c) => c.length > 0)) {
            lines.push(cells.join("\t"));
          }
          continue;
        }
        if (child.localName === "sdt" || child.localName === "sdtContent") {
          walkTableRows(child);
        }
      }
    };
    walkTableRows(tbl);
  };

  const walkBlockContainer = (container: Element) => {
    for (const child of Array.from(container.children)) {
      if (child.localName === "p") {
        const txbxList = child.getElementsByTagNameNS("*", "txbxContent");
        if (txbxList && txbxList.length > 0) {
          for (let i = 0; i < txbxList.length; i += 1) {
            walkBlockContainer(txbxList[i]);
          }
        }
        const txt = getParagraphText(child);
        if (txt) lines.push(txt);
        continue;
      }
      if (child.localName === "tbl") {
        walkTable(child);
        continue;
      }
      walkBlockContainer(child);
    }
  };

  walkBlockContainer(body);
  return lines.join("\n");
}

async function extractDocxToBatchText(bytes: Uint8Array): Promise<string> {
  const zip = await JSZip.loadAsync(bytes);
  const parts: string[] = [];
  const docFile = zip.file("word/document.xml");
  if (docFile) {
    parts.push(extractDocxXmlToText(await docFile.async("string")));
  }
  return parts.join("\n");
}

function extractLegacyDocToBatchText(bytes: Uint8Array): string {
  const parsed = parseLegacyDocBytes(bytes);
  const lines: string[] = [];
  for (const block of parsed.blocks) {
    if (block.type === "paragraph") {
      if (block.text.trim()) lines.push(block.text.trim());
    } else {
      lines.push(...gridRowsToTabLines(block.rows));
    }
  }
  return lines.length > 0 ? lines.join("\n") : parsed.plainText;
}

/**
 * Pure coordinate-based PDF line and column reconstructor.
 * Groups positioned spans by vertical baseline (y) and separates columns with `\t`
 * when horizontal gaps exceed typical inter-word spacing.
 */
export function reconstructPdfLinesFromTextItems(items: PdfTextSpanLike[]): string[] {
  interface PlacedSpan {
    text: string;
    x: number;
    y: number;
    width: number;
    height: number;
  }

  const spans: PlacedSpan[] = [];
  for (const item of items) {
    const text = (item.str ?? "").replace(/\u0000/g, "");
    if (!text.trim() || !Array.isArray(item.transform) || item.transform.length < 6) {
      continue;
    }
    const x = Number(item.transform[4]) || 0;
    const y = Number(item.transform[5]) || 0;
    const height = Math.abs(Number(item.height ?? item.transform[3]) || 10);
    const width = Math.max(0, Number(item.width) || text.length * height * 0.45);
    spans.push({ text, x, y, width, height });
  }

  if (spans.length === 0) return [];

  // Strict transitive weak ordering: sort strictly top-to-bottom by baseline y, then x.
  spans.sort((a, b) => (b.y !== a.y ? b.y - a.y : a.x - b.x));

  // Group into baseline buckets
  const rows: PlacedSpan[][] = [];
  for (const span of spans) {
    const currentRow = rows[rows.length - 1];
    if (!currentRow) {
      rows.push([span]);
      continue;
    }
    const avgY = currentRow.reduce((acc, s) => acc + s.y, 0) / currentRow.length;
    const tol = Math.max(2.5, Math.min(8, span.height * 0.48));
    if (Math.abs(span.y - avgY) <= tol) {
      currentRow.push(span);
    } else {
      rows.push([span]);
    }
  }

  const lines: string[] = [];
  for (const row of rows) {
    row.sort((a, b) => a.x - b.x);
    let line = "";
    let prevEnd = row[0].x;
    for (let i = 0; i < row.length; i += 1) {
      const sp = row[i];
      const part = sp.text.trim();
      if (!part) continue;
      if (i === 0 || !line) {
        line = part;
      } else {
        const gap = sp.x - prevEnd;
        const avgCharW = Math.max(3, sp.width / Math.max(1, sp.text.length));
        const colThreshold = Math.max(12, avgCharW * 2.2);
        if (gap >= colThreshold) {
          line += `\t${part}`;
        } else if (gap >= Math.max(1.5, avgCharW * 0.28)) {
          line += ` ${part}`;
        } else {
          line += part;
        }
      }
      prevEnd = Math.max(prevEnd, sp.x + sp.width);
    }
    if (line.trim()) {
      lines.push(line);
    }
  }
  return lines;
}

async function extractPdfToBatchText(bytes: Uint8Array): Promise<{
  text: string;
  pageCount: number;
  isLikelyScanned: boolean;
}> {
  const loadingTask = pdfjsLib.getDocument({
    data: new Uint8Array(bytes),
    useSystemFonts: true,
  });
  const pdf = await loadingTask.promise;
  const pageCount = pdf.numPages;
  const allLines: string[] = [];
  let totalNonSpaceChars = 0;

  try {
    for (let p = 1; p <= pageCount; p += 1) {
      const page = await pdf.getPage(p);
      const tc = await page.getTextContent();
      const rawItems: PdfTextSpanLike[] = [];
      for (const it of tc.items) {
        if ("str" in it && Array.isArray(it.transform)) {
          totalNonSpaceChars += it.str.replace(/\s+/g, "").length;
          rawItems.push({
            str: it.str,
            transform: it.transform as number[],
            width: "width" in it ? Number(it.width) : undefined,
            height: "height" in it ? Number(it.height) : undefined,
          });
        }
      }
      allLines.push(...reconstructPdfLinesFromTextItems(rawItems));
    }
  } finally {
    await pdf.cleanup();
    const destroyFn = (pdf as unknown as { destroy?: () => Promise<void> }).destroy;
    if (typeof destroyFn === "function") {
      await destroyFn.call(pdf);
    }
  }

  const isLikelyScanned =
    pageCount > 0 && totalNonSpaceChars < Math.max(20, pageCount * 15);
  return {
    text: allLines.join("\n"),
    pageCount,
    isLikelyScanned,
  };
}

const NOISE_CAS_CANDIDATE_RE =
  /(?<!\d)(\d{2,7})\s*[-‐‑‒–—−－]\s*(\d{2})\s*[-‐‑‒–—−－]\s*(\d)(?!\d)/g;

function maskInvalidCasTokensInText(rawText: string): {
  sanitizedText: string;
  filteredCount: number;
} {
  let filteredCount = 0;
  const sanitizedText = rawText.replace(
    NOISE_CAS_CANDIDATE_RE,
    (full, p1: string, p2: string, p3: string) => {
      const canonical = `${p1}-${p2}-${p3}`;
      if (isValidCasCheckDigit(canonical)) {
        return full;
      }
      filteredCount += 1;
      return "";
    },
  );
  return { sanitizedText, filteredCount };
}

interface ExtractedDocumentSections {
  sections: string[];
  pageCount?: number;
  isLikelyScannedPdf: boolean;
}

const FORMAT_EXTRACTORS: Record<
  SupportedSdsFileFormat,
  (bytes: Uint8Array) => Promise<ExtractedDocumentSections> | ExtractedDocumentSections
> = {
  pdf: async (bytes) => {
    const pdfRes = await extractPdfToBatchText(bytes);
    return {
      sections: [pdfRes.text],
      pageCount: pdfRes.pageCount,
      isLikelyScannedPdf: pdfRes.isLikelyScanned,
    };
  },
  xlsx: (bytes) => ({
    sections: extractWorkbookToBatchTexts(bytes, false),
    isLikelyScannedPdf: false,
  }),
  xls: (bytes) => ({
    sections: extractWorkbookToBatchTexts(bytes, false),
    isLikelyScannedPdf: false,
  }),
  csv: (bytes) => ({
    sections: extractWorkbookToBatchTexts(bytes, true),
    isLikelyScannedPdf: false,
  }),
  docx: async (bytes) => ({
    sections: [await extractDocxToBatchText(bytes)],
    isLikelyScannedPdf: false,
  }),
  doc: (bytes) => ({
    sections: [extractLegacyDocToBatchText(bytes)],
    isLikelyScannedPdf: false,
  }),
  text: (bytes) => ({
    sections: [decodeTextBytesWithFallback(bytes)],
    isLikelyScannedPdf: false,
  }),
};

export async function parseSdsFileBytes(
  fileName: string,
  bytes: Uint8Array,
  defaultUnit: ConcentrationUnit = "%",
): Promise<ParsedSdsSingleFileResult> {
  const format = inferSdsFileFormat(fileName, bytes);
  if (!format) {
    throw new Error(
      `不支持的文件格式（${fileName}），当前支持 PDF、Excel (.xlsx/.xls/.csv)、Word (.docx/.doc) 与文本文件`,
    );
  }

  const { sections: extractedSections, pageCount, isLikelyScannedPdf } =
    await FORMAT_EXTRACTORS[format](bytes);

  const validRows: ParsedCasBatchRow[] = [];
  let filteredNoiseCasCount = 0;

  for (const sectionText of extractedSections) {
    if (!sectionText.trim()) continue;
    const { sanitizedText, filteredCount } = maskInvalidCasTokensInText(sectionText);
    filteredNoiseCasCount += filteredCount;
    const parsed = parseCasBatchText(sanitizedText, defaultUnit);
    for (const row of parsed.rows) {
      if (isValidCasCheckDigit(row.cas_no) || isUndisclosedCasToken(row.cas_no)) {
        validRows.push(row);
      } else {
        filteredNoiseCasCount += 1;
      }
    }
  }

  let warning: string | null = null;
  if (isLikelyScannedPdf && validRows.length === 0) {
    warning = `${fileName}（${pageCount ?? 0} 页）未检测到可选中文字层，疑似扫描图片版 PDF，请改用文字版 SDS、Excel/Word 原件，或 OCR 后使用「批量识别」粘贴`;
  } else if (validRows.length === 0) {
    warning = `${fileName} 中未识别出有效 CAS 号`;
  }

  return {
    fileName,
    format,
    rows: validRows,
    filteredNoiseCasCount,
    isLikelyScannedPdf: isLikelyScannedPdf && validRows.length === 0,
    pageCount,
    warning,
  };
}

export async function parseMultipleSdsFiles(
  inputs: Array<{ fileName: string; bytes: Uint8Array }>,
  defaultUnit: ConcentrationUnit = "%",
): Promise<ParsedSdsBatchFilesResult> {
  const files: ParsedSdsSingleFileResult[] = [];
  const allRows: ParsedCasBatchRow[] = [];
  const errors: string[] = [];
  const scannedPdfFiles: string[] = [];
  let totalFilteredNoiseCas = 0;

  for (const item of inputs) {
    try {
      const res = await parseSdsFileBytes(item.fileName, item.bytes, defaultUnit);
      files.push(res);
      allRows.push(...res.rows);
      totalFilteredNoiseCas += res.filteredNoiseCasCount;
      if (res.isLikelyScannedPdf) {
        scannedPdfFiles.push(res.fileName);
      }
    } catch (err: unknown) {
      errors.push(err instanceof Error ? err.message : String(err));
    }
  }

  return {
    rows: allRows,
    files,
    errors,
    totalFilteredNoiseCas,
    scannedPdfFiles,
  };
}
