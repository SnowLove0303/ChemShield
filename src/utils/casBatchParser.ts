import type { CasInputRow, ConcentrationUnit } from "../services/cas";

export interface ParsedCasBatchRow {
  cas_no: string;
  content_raw: string | null;
  unit: ConcentrationUnit;
  material_note: string | null;
  source_line: number;
  unit_source: "explicit" | "header" | "default";
}

export interface SkippedLineInfo {
  line_number: number;
  text: string;
  reason: "header" | "no_cas";
}

export interface CasBatchParseResult {
  rows: ParsedCasBatchRow[];
  skippedLines: SkippedLineInfo[];
  detectedHeaderUnit: ConcentrationUnit | null;
  mode: "tabular" | "freetext" | "mixed";
}

const CAS_GLOBAL_RE =
  /(?<!\d)(\d{2,7})\s*[-‐‑‒–—−－]\s*(\d{2})\s*[-‐‑‒–—−－]\s*(\d)(?!\d)/g;

const EC_NUMBER_ONLY_RE = /^\d{3}-\d{3}-\d$/;
const PURE_INDEX_RE = /^\(?\d{1,4}\)?[.)、]?$/;
const LEADING_LIST_INDEX_RE = /^\s*(?:\(?\d{1,3}\)?\s*[.)、\]]\s*|\d{1,3}\s+(?=\S))/;

const QUALITATIVE_ONLY_RE =
  /^(?:n\.?\s*d\.?|n\/a|na|none|nil|null|-+|—+|–+|trace|bal(?:ance)?|q\.?\s*s\.?|未检出|未测|痕量|微量|余量|补足|适量|无|定性|保密)$/i;

const HEADER_CONTENT_HINT_RE =
  /(?:含量|浓度|比例|占比|质量分数|质量百分比|重量百分比|配比|组分含量|wt\s*%|w\/w|conc|content|percent|ratio|amount|ppm|mg\/kg|%)/i;

const HEADER_UNIT_HINT_RE = /^(?:单位|计量单位|含量单位|unit|units)$/i;
const HEADER_INDEX_HINT_RE = /^(?:序号|编号|项次|行号|no\.?|#|id|seq|index)$/i;
const HEADER_CAS_HINT_RE = /(?:cas|化学文摘|登录号)/i;
const HEADER_GENERIC_HINT_RE =
  /(?:化学品|物质|成分|原料|组分|名称|name|substance|chemical|material|备注|remark|note|ec|einecs)/i;

const STANDALONE_UNIT_RE =
  /^(?:(mg\s*\/\s*kg|毫克\s*\/\s*千克)|(ppm)|(%|wt\s*%|w\s*\/\s*w|%\s*\(?\s*w\s*\/\s*w\s*\)?|质量分数\s*%?))$/i;

const CONC_CORE =
  "(?:(?:<=|>=|<|>|≤|≥|不大于|不超过|小于等于|大于等于|小于|大于|低于|高于)\\s*)?\\d+(?:\\.\\d+)?(?:\\s*(?:[-~～—–−至]|to|\\+\\/-|±)\\s*\\d+(?:\\.\\d+)?)?";

const CONC_WITH_UNIT_RE = new RegExp(
  `(?<![\\dA-Za-z._-])(${CONC_CORE})\\s*(mg\\s*\\/\\s*kg|毫克\\s*\\/\\s*千克|ppm|wt\\s*%|%\\s*(?:\\(\\s*w\\s*\\/\\s*w\\s*\\))?|w\\s*\\/\\s*w)(?![A-Za-z0-9\\u4e00-\\u9fff_-])`,
  "i",
);

const CONC_STANDALONE_CELL_RE = new RegExp(
  `^\\s*(${CONC_CORE})\\s*(mg\\s*\\/\\s*kg|毫克\\s*\\/\\s*千克|ppm|wt\\s*%|%\\s*(?:\\(\\s*w\\s*\\/\\s*w\\s*\\))?|w\\s*\\/\\s*w)?\\s*$`,
  "i",
);

const CONC_BARE_FREETEXT_RE = new RegExp(
  `(?<![\\dA-Za-z._-])(${CONC_CORE})(?!(?:\\s*[-‐‑‒–—−]\\s*[A-Za-z\\u4e00-\\u9fff])|[A-Za-z\\u4e00-\\u9fff.,])`,
  "i",
);

function normalizeFullWidth(input: string): string {
  let out = "";
  for (let i = 0; i < input.length; i += 1) {
    const code = input.charCodeAt(i);
    if (code === 0x3000) {
      out += " ";
    } else if (code >= 0xff01 && code <= 0xff5e) {
      out += String.fromCharCode(code - 0xfee0);
    } else if (code === 0x2264) {
      out += "<=";
    } else if (code === 0x2265) {
      out += ">=";
    } else {
      out += input[i];
    }
  }
  return out;
}

function normalizeUnitToken(raw: string | undefined | null): ConcentrationUnit | null {
  if (!raw) return null;
  const cleaned = normalizeFullWidth(raw).trim().toLowerCase().replace(/\s+/g, "");
  if (!cleaned) return null;
  if (cleaned.includes("mg/kg") || cleaned.includes("毫克/千克")) return "mg/kg";
  if (cleaned.includes("ppm")) return "ppm";
  if (
    cleaned.includes("%") ||
    cleaned.includes("wt%") ||
    cleaned.includes("w/w") ||
    cleaned.includes("质量百分比") ||
    cleaned.includes("重量百分比")
  ) {
    return "%";
  }
  return null;
}

function normalizeConcentrationExpr(raw: string): string | null {
  let text = normalizeFullWidth(raw).trim();
  if (!text || QUALITATIVE_ONLY_RE.test(text) || EC_NUMBER_ONLY_RE.test(text)) {
    return null;
  }

  text = text
    .replace(/^(?:不超过|不大于|小于等于)\s*/i, "<=")
    .replace(/^(?:大于等于|不少于)\s*/i, ">=")
    .replace(/^(?:小于|低于)\s*/i, "<")
    .replace(/^(?:大于|高于)\s*/i, ">")
    .replace(/\s*\+\/-\s*/g, "±")
    .replace(/\s*±\s*/g, "±")
    .replace(/\s*(?:[~～—–−]|至|\bto\b)\s*/gi, "-")
    .replace(/\s*-\s*/g, "-")
    .replace(/^(<=|>=|<|>)\s+/, "$1")
    .trim();

  // Reject date-like 3-part tokens (e.g. 2026-12-08)
  if (/^\d{4}-\d{1,2}-\d{1,2}$/.test(text)) {
    return null;
  }

  if (/^(?:<=|>=|<|>)?\d+(?:\.\d+)?(?:[-±]\d+(?:\.\d+)?)?$/.test(text)) {
    return text;
  }
  return null;
}

interface CasMatch {
  cas: string;
  start: number;
  end: number;
}

function findCasMatches(text: string): CasMatch[] {
  const norm = normalizeFullWidth(text);
  const matches: CasMatch[] = [];
  CAS_GLOBAL_RE.lastIndex = 0;
  let m: RegExpExecArray | null = CAS_GLOBAL_RE.exec(norm);
  while (m !== null) {
    matches.push({
      cas: `${m[1]}-${m[2]}-${m[3]}`,
      start: m.index,
      end: m.index + m[0].length,
    });
    m = CAS_GLOBAL_RE.exec(norm);
  }
  return matches;
}

function parseCsvLine(line: string, delimiter: "," | ";"): string[] {
  const cells: string[] = [];
  let cur = "";
  let inQuotes = false;
  for (let i = 0; i < line.length; i += 1) {
    const ch = line[i];
    if (ch === '"') {
      if (inQuotes && line[i + 1] === '"') {
        cur += '"';
        i += 1;
      } else {
        inQuotes = !inQuotes;
      }
    } else if (!inQuotes && (ch === delimiter || (delimiter === "," && ch === "，") || (delimiter === ";" && ch === "；"))) {
      cells.push(cur.trim());
      cur = "";
    } else {
      cur += ch;
    }
  }
  cells.push(cur.trim());
  return cells;
}

type TableDelimiter = "tab" | "pipe" | "comma" | "semicolon" | "spaces";

function splitByDelimiter(line: string, kind: TableDelimiter): string[] {
  if (kind === "tab") {
    return line.split("\t").map((c) => c.trim());
  }
  if (kind === "pipe") {
    const stripped = line.trim().replace(/^\|/, "").replace(/\|$/, "");
    return stripped.split("|").map((c) => c.trim());
  }
  if (kind === "comma") {
    return parseCsvLine(line, ",");
  }
  if (kind === "semicolon") {
    return parseCsvLine(line, ";");
  }
  return line
    .trim()
    .split(/\s{2,}/)
    .map((c) => c.trim());
}

function isMarkdownDividerLine(line: string): boolean {
  const t = line.trim();
  return t.length >= 3 && /^[\s|:\-—–]+$/.test(t);
}

function stripBalancedOuterParens(raw: string): string {
  let text = raw.trim();
  const pairs: ReadonlyArray<[string, string]> = [
    ["(", ")"],
    ["（", "）"],
    ["[", "]"],
    ["【", "】"],
  ];
  let changed = true;
  while (changed && text.length >= 2) {
    changed = false;
    for (const [open, close] of pairs) {
      if (text.startsWith(open) && text.endsWith(close)) {
        let depth = 0;
        let wrapsAll = true;
        for (let i = 0; i < text.length; i += 1) {
          if (text[i] === open) depth += 1;
          else if (text[i] === close) depth -= 1;
          if (depth === 0 && i < text.length - 1) {
            wrapsAll = false;
            break;
          }
        }
        if (wrapsAll && depth === 0) {
          text = text.slice(1, -1).trim();
          changed = true;
        }
      }
    }
  }
  return text;
}

function stripUnmatchedEdgeParens(raw: string): string {
  let text = raw.trim();
  const openCount = (s: string, ch: string) => s.split(ch).length - 1;
  // Strip unmatched leading closing brackets
  while (/^[)\]）】]/.test(text)) {
    text = text.slice(1).trim();
  }
  // Strip unmatched trailing opening brackets
  while (/[(\[（【]$/.test(text)) {
    text = text.slice(0, -1).trim();
  }
  // Strip unmatched single leading '(' or '（' if there is no matching closer
  if (text.startsWith("(") && openCount(text, "(") > openCount(text, ")")) {
    text = text.slice(1).trim();
  }
  if (text.startsWith("（") && openCount(text, "（") > openCount(text, "）")) {
    text = text.slice(1).trim();
  }
  if (text.endsWith(")") && openCount(text, ")") > openCount(text, "(")) {
    text = text.slice(0, -1).trim();
  }
  if (text.endsWith("）") && openCount(text, "）") > openCount(text, "（")) {
    text = text.slice(0, -1).trim();
  }
  return text;
}

function cleanMaterialText(raw: string): string | null {
  let text = raw
    .replace(/\bCAS(?:\s*(?:No\.?|Number|#|号|编号))?\s*[:：]?\s*/gi, " ")
    .replace(/(?:含量|占比|浓度|质量分数|配比|比例|备注|余量约|余量|约占|约为)\s*[:：]?\s*(?=$|[\s,，;；(（\[【])/g, " ")
    .replace(/(?:^|[\s,，;；])约(?=$|[\s,，;；(（\[【])/g, " ")
    .replace(/\b(?:content|conc\.?|weight|wt\s*%|w\s*\/\s*w)\s*[:：]?\s*(?=$|[\s,，;；(（\[【])/gi, " ")
    .replace(/\(\s*\)|（\s*）|\[\s*\]|【\s*】/g, "")
    .replace(/^[\s,，;；:：\-—–/]+/, "")
    .replace(/[\s,，;；:：\-—–/]+$/, "")
    .replace(/\s{2,}/g, " ")
    .trim();

  text = stripUnmatchedEdgeParens(text);
  text = stripBalancedOuterParens(text);
  text = text
    .replace(/^[\s,，;；:：\-—–/]+/, "")
    .replace(/[\s,，;；:：\-—–/]+$/, "")
    .trim();

  if (!text || QUALITATIVE_ONLY_RE.test(text) || PURE_INDEX_RE.test(text)) {
    return null;
  }
  return text;
}

function joinMaterialNoteParts(parts: string[]): string | null {
  const unique: string[] = [];
  for (const part of parts) {
    const clean = part.trim();
    if (!clean) continue;
    if (!unique.includes(clean)) {
      unique.push(clean);
    }
  }
  if (unique.length === 0) return null;
  if (unique.length === 1) return unique[0];
  return `${unique[0]}（${unique.slice(1).join("，")}）`;
}

function parseCellConcentration(
  rawCell: string,
): { content: string | null; unit: ConcentrationUnit | null; isQualitativeMarker: boolean } | null {
  const norm = normalizeFullWidth(rawCell).trim();
  if (!norm) return null;
  if (QUALITATIVE_ONLY_RE.test(norm)) {
    return { content: null, unit: null, isQualitativeMarker: true };
  }
  if (EC_NUMBER_ONLY_RE.test(norm)) {
    return null;
  }

  const m = CONC_STANDALONE_CELL_RE.exec(norm);
  if (m) {
    const content = normalizeConcentrationExpr(m[1]);
    if (content) {
      return {
        content,
        unit: normalizeUnitToken(m[2]),
        isQualitativeMarker: false,
      };
    }
  }

  const withUnit = CONC_WITH_UNIT_RE.exec(norm);
  if (withUnit) {
    const content = normalizeConcentrationExpr(withUnit[1]);
    const unit = normalizeUnitToken(withUnit[2]);
    if (content && unit) {
      return { content, unit, isQualitativeMarker: false };
    }
  }
  return null;
}

function detectTableDelimiter(lines: Array<{ num: number; text: string }>): TableDelimiter | null {
  const casLines = lines.filter((l) => findCasMatches(l.text).length === 1);
  if (casLines.length === 0) return null;

  if (casLines.some((l) => l.text.includes("\t"))) {
    return "tab";
  }
  if (casLines.every((l) => l.text.includes("|"))) {
    return "pipe";
  }

  // Comma CSV only if >= 2 lines split consistently into >= 2 cells and CAS aligns on a column
  for (const kind of ["comma", "semicolon", "spaces"] as const) {
    const splits = casLines.map((l) => splitByDelimiter(l.text, kind));
    const multiColCount = splits.filter((cols) => cols.length >= 2).length;
    if (multiColCount < Math.max(2, Math.ceil(casLines.length * 0.7))) {
      continue;
    }
    const casColIndices = splits.map((cols) =>
      cols.findIndex((cell) => findCasMatches(cell).length === 1),
    );
    if (casColIndices.every((idx) => idx >= 0) && new Set(casColIndices).size === 1) {
      return kind;
    }
  }
  return null;
}

function looksLikeHeaderRow(cells: string[]): boolean {
  if (cells.length < 2) return false;
  if (cells.some((c) => findCasMatches(c).length > 0)) return false;
  let score = 0;
  for (const cell of cells) {
    const norm = normalizeFullWidth(cell).trim();
    if (!norm) continue;
    if (HEADER_CAS_HINT_RE.test(norm)) score += 2;
    else if (HEADER_CONTENT_HINT_RE.test(norm)) score += 2;
    else if (HEADER_UNIT_HINT_RE.test(norm) || HEADER_INDEX_HINT_RE.test(norm)) score += 1;
    else if (HEADER_GENERIC_HINT_RE.test(norm)) score += 1;
  }
  return score >= 2;
}

function parseFreeTextSegment(
  segment: string,
  lineNumber: number,
  defaultUnit: ConcentrationUnit,
  headerUnit: ConcentrationUnit | null,
): ParsedCasBatchRow | null {
  const norm = normalizeFullWidth(segment);
  const matches = findCasMatches(norm);
  if (matches.length === 0) return null;

  const anchor = matches[0];
  let left = norm.slice(0, anchor.start).replace(LEADING_LIST_INDEX_RE, "");
  let right = norm.slice(anchor.end);

  // Strip matched wrapper brackets directly enclosing the CAS token, e.g. "去离子水(7732-18-5)"
  if (/[(\[（【]\s*$/.test(left) && /^\s*[)\]）】]/.test(right)) {
    left = left.replace(/[(\[（【]\s*$/, "");
    right = right.replace(/^\s*[)\]）】]/, "");
  }

  let contentRaw: string | null = null;
  let explicitUnit: ConcentrationUnit | null = null;

  // 1. Prefer explicit concentration + unit on the right of CAS
  const rightWithUnit = CONC_WITH_UNIT_RE.exec(right);
  if (rightWithUnit) {
    contentRaw = normalizeConcentrationExpr(rightWithUnit[1]);
    explicitUnit = normalizeUnitToken(rightWithUnit[2]);
    if (contentRaw) {
      right =
        right.slice(0, rightWithUnit.index) +
        " " +
        right.slice(rightWithUnit.index + rightWithUnit[0].length);
    }
  }

  // 2. Next check explicit concentration + unit on the left of CAS
  if (!contentRaw) {
    const leftWithUnit = CONC_WITH_UNIT_RE.exec(left);
    if (leftWithUnit) {
      contentRaw = normalizeConcentrationExpr(leftWithUnit[1]);
      explicitUnit = normalizeUnitToken(leftWithUnit[2]);
      if (contentRaw) {
        left =
          left.slice(0, leftWithUnit.index) +
          " " +
          left.slice(leftWithUnit.index + leftWithUnit[0].length);
      }
    }
  }

  // 3. Next check bare concentration expression on the right of CAS (avoiding IUPAC prefix numbers on the left)
  if (!contentRaw) {
    const bareMatch = CONC_BARE_FREETEXT_RE.exec(right);
    if (bareMatch) {
      const candidate = normalizeConcentrationExpr(bareMatch[1]);
      if (candidate) {
        contentRaw = candidate;
        const afterToken = right.slice(bareMatch.index + bareMatch[0].length);
        const unitAfter = /^\s*(mg\s*\/\s*kg|毫克\s*\/\s*千克|ppm|wt\s*%|%|w\s*\/\s*w)/i.exec(
          afterToken,
        );
        if (unitAfter) {
          explicitUnit = normalizeUnitToken(unitAfter[1]);
          right =
            right.slice(0, bareMatch.index) +
            " " +
            afterToken.slice(unitAfter[0].length);
        } else {
          right =
            right.slice(0, bareMatch.index) +
            " " +
            afterToken;
        }
      }
    }
  }

  const leftNote = cleanMaterialText(left);
  const rightNote = cleanMaterialText(right);
  const noteParts = [leftNote, rightNote].filter((part): part is string => Boolean(part));
  const materialNote = joinMaterialNoteParts(noteParts);

  const resolvedUnit: ConcentrationUnit = explicitUnit ?? headerUnit ?? defaultUnit;
  const unitSource: ParsedCasBatchRow["unit_source"] = explicitUnit
    ? "explicit"
    : headerUnit
      ? "header"
      : "default";

  return {
    cas_no: anchor.cas,
    content_raw: contentRaw,
    unit: resolvedUnit,
    material_note: materialNote,
    source_line: lineNumber,
    unit_source: unitSource,
  };
}

function parseFreeTextLine(
  line: string,
  lineNumber: number,
  defaultUnit: ConcentrationUnit,
  headerUnit: ConcentrationUnit | null,
): ParsedCasBatchRow[] {
  const norm = normalizeFullWidth(line);
  const matches = findCasMatches(norm);
  if (matches.length === 0) return [];
  if (matches.length === 1) {
    const row = parseFreeTextSegment(line, lineNumber, defaultUnit, headerUnit);
    return row ? [row] : [];
  }

  // Multiple CAS on one line: split by semicolon if each segment has CAS, otherwise slice between anchors
  const semiParts = norm.split(/[;；]/).map((s) => s.trim()).filter(Boolean);
  if (semiParts.length >= 2 && semiParts.every((p) => findCasMatches(p).length <= 1)) {
    const rows: ParsedCasBatchRow[] = [];
    for (const part of semiParts) {
      const row = parseFreeTextSegment(part, lineNumber, defaultUnit, headerUnit);
      if (row) rows.push(row);
    }
    return rows;
  }

  const rows: ParsedCasBatchRow[] = [];
  for (let i = 0; i < matches.length; i += 1) {
    const start = i === 0 ? 0 : matches[i - 1].end;
    const end = i + 1 < matches.length ? matches[i + 1].start : norm.length;
    const slice = norm.slice(start, end);
    const row = parseFreeTextSegment(slice, lineNumber, defaultUnit, headerUnit);
    if (row) rows.push(row);
  }
  return rows;
}

function stripOuterQuotes(cell: string): string {
  const trimmed = cell.trim();
  if (trimmed.length >= 2 && trimmed.startsWith('"') && trimmed.endsWith('"')) {
    return trimmed.slice(1, -1).replace(/""/g, '"');
  }
  return trimmed;
}

/**
 * Detects Word/PDF/Excel multiline-cell pastes where each Tab-separated column block
 * holds multiple newline-separated entries (e.g. SDS Section 3 merged-cell tables),
 * and transposes them by row index into standard Tab-delimited rows.
 */
function tryTransposeColumnBlocks(rawText: string): string | null {
  const normalized = rawText.replace(/\r\n/g, "\n").replace(/\r/g, "\n");
  if (!normalized.includes("\t") || !normalized.includes("\n")) {
    return null;
  }

  // Optional single-line header row above the multiline column blocks
  let headerLine: string | null = null;
  let bodyText = normalized;
  const firstNl = normalized.indexOf("\n");
  if (firstNl > 0) {
    const firstLine = normalized.slice(0, firstNl);
    if (firstLine.includes("\t")) {
      const headerCells = firstLine.split("\t").map((c) => c.trim());
      if (looksLikeHeaderRow(headerCells) && findCasMatches(firstLine).length === 0) {
        headerLine = firstLine;
        bodyText = normalized.slice(firstNl + 1);
      }
    }
  }

  const rawBlocks = bodyText.split("\t");
  if (rawBlocks.length < 2 || rawBlocks.length > 6) {
    return null;
  }

  const colLines: string[][] = rawBlocks.map((block) =>
    stripOuterQuotes(block)
      .split("\n")
      .map((l) => l.trim())
      .filter((l) => l.length > 0 && !isMarkdownDividerLine(l)),
  );

  // Structural guard: must have a dedicated CAS column block (>= 2 CAS lines)
  // AND a distinct concentration column block (>= 2 parseable concentration lines).
  let casBlockIdx = -1;
  let concBlockIdx = -1;
  for (let col = 0; col < colLines.length; col += 1) {
    const lines = colLines[col];
    if (lines.length < 2) continue;
    const casLineCount = lines.filter((l) => findCasMatches(l).length === 1).length;
    const concLineCount = lines.filter((l) => {
      const p = parseCellConcentration(l);
      return Boolean(p && (p.content !== null || p.isQualitativeMarker));
    }).length;
    if (casLineCount >= 2 && casBlockIdx === -1) {
      casBlockIdx = col;
    } else if (concLineCount >= 2 && concBlockIdx === -1) {
      concBlockIdx = col;
    }
  }

  if (casBlockIdx === -1 || concBlockIdx === -1) {
    return null;
  }

  const maxRows = Math.max(...colLines.map((c) => c.length));
  const outRows: string[] = [];
  if (headerLine) {
    outRows.push(headerLine);
  }
  for (let r = 0; r < maxRows; r += 1) {
    outRows.push(colLines.map((c) => c[r] ?? "").join("\t"));
  }
  return outRows.join("\n");
}

export function parseCasBatchText(
  rawText: string,
  defaultUnit: ConcentrationUnit = "%",
): CasBatchParseResult {
  const effectiveText = tryTransposeColumnBlocks(rawText) ?? rawText;
  const rawLines = effectiveText.replace(/\r\n/g, "\n").replace(/\r/g, "\n").split("\n");
  const nonEmptyLines: Array<{ num: number; text: string }> = [];
  for (let i = 0; i < rawLines.length; i += 1) {
    const trimmed = rawLines[i].trim();
    if (trimmed && !isMarkdownDividerLine(trimmed)) {
      nonEmptyLines.push({ num: i + 1, text: rawLines[i] });
    }
  }

  if (nonEmptyLines.length === 0) {
    return {
      rows: [],
      skippedLines: [],
      detectedHeaderUnit: null,
      mode: "freetext",
    };
  }

  const delimiter = detectTableDelimiter(nonEmptyLines);
  if (!delimiter) {
    const rows: ParsedCasBatchRow[] = [];
    const skippedLines: SkippedLineInfo[] = [];
    let detectedHeaderUnit: ConcentrationUnit | null = null;

    for (const entry of nonEmptyLines) {
      const parsed = parseFreeTextLine(entry.text, entry.num, defaultUnit, detectedHeaderUnit);
      if (parsed.length > 0) {
        rows.push(...parsed);
      } else {
        const unitHint =
          HEADER_CONTENT_HINT_RE.test(normalizeFullWidth(entry.text))
            ? normalizeUnitToken(entry.text)
            : null;
        if (rows.length === 0 && unitHint) {
          detectedHeaderUnit = unitHint;
          skippedLines.push({ line_number: entry.num, text: entry.text.trim(), reason: "header" });
        } else {
          skippedLines.push({ line_number: entry.num, text: entry.text.trim(), reason: "no_cas" });
        }
      }
    }

    return {
      rows,
      skippedLines,
      detectedHeaderUnit,
      mode: "freetext",
    };
  }

  // Tabular mode with column role inference & header-unit inheritance
  const splitRows = nonEmptyLines.map((entry) => ({
    ...entry,
    cells: splitByDelimiter(entry.text, delimiter),
    casMatches: findCasMatches(entry.text),
  }));

  const singleCasRows = splitRows.filter((r) => r.casMatches.length === 1 && r.cells.length >= 2);
  const casColFreq = new Map<number, number>();
  for (const r of singleCasRows) {
    const idx = r.cells.findIndex((c) => findCasMatches(c).length === 1);
    if (idx >= 0) {
      casColFreq.set(idx, (casColFreq.get(idx) ?? 0) + 1);
    }
  }

  let primaryCasCol = -1;
  let bestFreq = 0;
  for (const [col, freq] of casColFreq.entries()) {
    if (freq > bestFreq) {
      bestFreq = freq;
      primaryCasCol = col;
    }
  }

  let headerContentCol: number | null = null;
  let headerUnitCol: number | null = null;
  let indexCol: number | null = null;
  let detectedHeaderUnit: ConcentrationUnit | null = null;
  const headerLineNums = new Set<number>();

  // Inspect lines preceding first CAS row for header metadata
  const firstCasIdx = splitRows.findIndex((r) => r.casMatches.length > 0);
  if (firstCasIdx > 0) {
    for (let i = 0; i < firstCasIdx; i += 1) {
      const candidate = splitRows[i];
      if (looksLikeHeaderRow(candidate.cells)) {
        headerLineNums.add(candidate.num);
        for (let col = 0; col < candidate.cells.length; col += 1) {
          if (col === primaryCasCol) continue;
          const cellNorm = normalizeFullWidth(candidate.cells[col]).trim();
          if (!cellNorm) continue;
          if (HEADER_UNIT_HINT_RE.test(cellNorm)) {
            headerUnitCol = col;
          } else if (HEADER_INDEX_HINT_RE.test(cellNorm)) {
            indexCol = col;
          } else if (HEADER_CONTENT_HINT_RE.test(cellNorm)) {
            headerContentCol = col;
            const u = normalizeUnitToken(cellNorm);
            if (u) detectedHeaderUnit = u;
          }
        }
      }
    }
  }

  // Infer pure monotonic index column at col 0 if not declared by header
  if (indexCol === null && primaryCasCol > 0 && singleCasRows.length >= 2) {
    const allPureIdx = singleCasRows.every((r) => PURE_INDEX_RE.test(r.cells[0] ?? ""));
    if (allPureIdx) {
      indexCol = 0;
    }
  }

  const rows: ParsedCasBatchRow[] = [];
  const skippedLines: SkippedLineInfo[] = [];
  let usedFreetextFallback = false;

  for (const entry of splitRows) {
    if (headerLineNums.has(entry.num)) {
      skippedLines.push({ line_number: entry.num, text: entry.text.trim(), reason: "header" });
      continue;
    }

    if (entry.casMatches.length === 0) {
      skippedLines.push({ line_number: entry.num, text: entry.text.trim(), reason: "no_cas" });
      continue;
    }

    if (entry.casMatches.length > 1 || entry.cells.length < 2) {
      usedFreetextFallback = true;
      rows.push(...parseFreeTextLine(entry.text, entry.num, defaultUnit, detectedHeaderUnit));
      continue;
    }

    const casCol = entry.cells.findIndex((c) => findCasMatches(c).length === 1);
    if (casCol < 0) {
      usedFreetextFallback = true;
      rows.push(...parseFreeTextLine(entry.text, entry.num, defaultUnit, detectedHeaderUnit));
      continue;
    }

    const casCell = entry.cells[casCol];
    const casMatch = findCasMatches(casCell)[0];
    const casCellRemainder = cleanMaterialText(
      normalizeFullWidth(casCell).slice(0, casMatch.start) +
        " " +
        normalizeFullWidth(casCell).slice(casMatch.end),
    );

    // 1. Identify standalone unit column
    let unitColUsed: number | null = null;
    let standaloneUnit: ConcentrationUnit | null = null;
    if (headerUnitCol !== null && headerUnitCol < entry.cells.length && headerUnitCol !== casCol) {
      const u = normalizeUnitToken(entry.cells[headerUnitCol]);
      if (u) {
        standaloneUnit = u;
        unitColUsed = headerUnitCol;
      }
    }
    if (standaloneUnit === null) {
      for (let col = 0; col < entry.cells.length; col += 1) {
        if (col === casCol || col === indexCol) continue;
        const normCell = normalizeFullWidth(entry.cells[col]).trim();
        if (STANDALONE_UNIT_RE.test(normCell)) {
          standaloneUnit = normalizeUnitToken(normCell);
          unitColUsed = col;
          break;
        }
      }
    }

    // 2. Identify concentration column
    let contentColUsed: number | null = null;
    let contentRaw: string | null = null;
    let cellUnit: ConcentrationUnit | null = null;

    if (
      headerContentCol !== null &&
      headerContentCol < entry.cells.length &&
      headerContentCol !== casCol &&
      headerContentCol !== unitColUsed
    ) {
      const parsed = parseCellConcentration(entry.cells[headerContentCol]);
      if (parsed) {
        contentColUsed = headerContentCol;
        contentRaw = parsed.content;
        cellUnit = parsed.unit;
      } else if (!entry.cells[headerContentCol].trim()) {
        // Blank concentration cell under explicit concentration header -> qualitative row
        contentColUsed = headerContentCol;
      }
    }

    if (contentColUsed === null) {
      // Search columns right of CAS first, then left of CAS (excluding indexCol)
      const searchOrder: number[] = [];
      for (let col = casCol + 1; col < entry.cells.length; col += 1) {
        if (col !== indexCol && col !== unitColUsed) searchOrder.push(col);
      }
      for (let col = 0; col < casCol; col += 1) {
        if (col !== indexCol && col !== unitColUsed) searchOrder.push(col);
      }

      for (const col of searchOrder) {
        const parsed = parseCellConcentration(entry.cells[col]);
        if (parsed && (parsed.content !== null || parsed.isQualitativeMarker)) {
          contentColUsed = col;
          contentRaw = parsed.content;
          cellUnit = parsed.unit;
          break;
        }
      }
    }

    // 3. Keep only the primary concise raw-material name (discard verbose trailing remark columns)
    const noteParts: string[] = [];
    if (casCellRemainder) {
      noteParts.push(casCellRemainder);
    }
    if (noteParts.length === 0) {
      for (let col = 0; col < entry.cells.length; col += 1) {
        if (col === casCol || col === contentColUsed || col === unitColUsed || col === indexCol) {
          continue;
        }
        const rawCell = entry.cells[col].trim();
        if (!rawCell || EC_NUMBER_ONLY_RE.test(normalizeFullWidth(rawCell))) {
          continue;
        }
        const cleaned = cleanMaterialText(rawCell);
        if (cleaned) {
          noteParts.push(cleaned);
          break;
        }
      }
    }

    const explicitUnit = cellUnit ?? standaloneUnit;
    const resolvedUnit: ConcentrationUnit = explicitUnit ?? detectedHeaderUnit ?? defaultUnit;
    const unitSource: ParsedCasBatchRow["unit_source"] = explicitUnit
      ? "explicit"
      : detectedHeaderUnit
        ? "header"
        : "default";

    rows.push({
      cas_no: casMatch.cas,
      content_raw: contentRaw,
      unit: resolvedUnit,
      material_note: joinMaterialNoteParts(noteParts),
      source_line: entry.num,
      unit_source: unitSource,
    });
  }

  return {
    rows,
    skippedLines,
    detectedHeaderUnit,
    mode: usedFreetextFallback ? "mixed" : "tabular",
  };
}

export function toCasInputRowsFromBatch(
  parsedRows: ParsedCasBatchRow[],
  startSeq: number,
): CasInputRow[] {
  return parsedRows.map((row, idx) => ({
    row_id: `cas-row-${startSeq + idx}`,
    cas_no: row.cas_no,
    content_raw: row.content_raw,
    unit: row.unit,
    material_note: row.material_note,
  }));
}
