import * as XLSX from "xlsx";

export type LegacyDocBlock =
  | { type: "paragraph"; text: string }
  | { type: "table"; rows: string[][] };

export interface ParsedLegacyDoc {
  blocks: LegacyDocBlock[];
  plainText: string;
}

const CP1252_EXTRA: Record<number, number> = {
  0x80: 0x20ac,
  0x82: 0x201a,
  0x83: 0x0192,
  0x84: 0x201e,
  0x85: 0x2026,
  0x86: 0x2020,
  0x87: 0x2021,
  0x88: 0x02c6,
  0x89: 0x2030,
  0x8a: 0x0160,
  0x8b: 0x2039,
  0x8c: 0x0152,
  0x8e: 0x017d,
  0x91: 0x2018,
  0x92: 0x2019,
  0x93: 0x201c,
  0x94: 0x201d,
  0x95: 0x2022,
  0x96: 0x2013,
  0x97: 0x2014,
  0x98: 0x02dc,
  0x99: 0x2122,
  0x9a: 0x0161,
  0x9b: 0x203a,
  0x9c: 0x0153,
  0x9e: 0x017e,
  0x9f: 0x0178,
};

function decodeCp1252(bytes: Uint8Array, start: number, len: number): string {
  const end = Math.min(bytes.length, start + len);
  let out = "";
  for (let i = start; i < end; i += 1) {
    const b = bytes[i];
    const mapped = b >= 0x80 && b <= 0x9f ? CP1252_EXTRA[b] ?? b : b;
    out += String.fromCharCode(mapped);
  }
  return out;
}

function decodeUtf16Le(bytes: Uint8Array, start: number, charCount: number): string {
  const byteEnd = Math.min(bytes.length, start + charCount * 2);
  let out = "";
  for (let i = start; i + 1 < byteEnd; i += 2) {
    const code = bytes[i] | (bytes[i + 1] << 8);
    out += String.fromCharCode(code);
  }
  return out;
}

function stripWordFields(raw: string): string {
  // MS-DOC fields: \x13 <instruction> \x14 <visible result> \x15
  let out = "";
  let depth = 0;
  let inResultStack: boolean[] = [];

  for (let i = 0; i < raw.length; i += 1) {
    const ch = raw.charCodeAt(i);
    if (ch === 0x13) {
      depth += 1;
      inResultStack.push(false);
    } else if (ch === 0x14 && depth > 0) {
      inResultStack[inResultStack.length - 1] = true;
    } else if (ch === 0x15 && depth > 0) {
      depth -= 1;
      inResultStack.pop();
    } else if (depth === 0 || inResultStack[inResultStack.length - 1]) {
      // Skip embedded object/drawing anchors \x01, \x08
      if (ch !== 0x01 && ch !== 0x08 && ch !== 0x13 && ch !== 0x14 && ch !== 0x15) {
        out += raw[i];
      }
    }
  }
  return out;
}

function buildBlocksFromWordStream(streamText: string): ParsedLegacyDoc {
  const cleaned = stripWordFields(streamText)
    .replace(/\x0b/g, "\n")
    .replace(/\x0c/g, "\r")
    .replace(/\u0000/g, "");

  const blocks: LegacyDocBlock[] = [];
  const plainLines: string[] = [];

  let currentTableRows: string[][] = [];
  let currentRowCells: string[] = [];
  let buf = "";

  const flushTable = () => {
    if (currentTableRows.length > 0) {
      const maxCols = Math.max(1, ...currentTableRows.map((r) => r.length));
      const normalized = currentTableRows.map((r) => {
        const copy = [...r];
        while (copy.length < maxCols) copy.push("");
        return copy;
      });
      blocks.push({ type: "table", rows: normalized });
      for (const r of normalized) {
        const line = r.filter((c) => c.trim().length > 0).join("\t");
        if (line) plainLines.push(line);
      }
      currentTableRows = [];
    }
  };

  for (let i = 0; i < cleaned.length; i += 1) {
    const ch = cleaned.charCodeAt(i);
    if (ch === 0x07) {
      // In MS-DOC, \x07 ends a table cell; an empty cell immediately followed by \x07 ends the table row.
      if (buf.length === 0 && currentRowCells.length > 0) {
        currentTableRows.push(currentRowCells);
        currentRowCells = [];
      } else {
        currentRowCells.push(buf.trim());
        buf = "";
      }
    } else if (ch === 0x0d || ch === 0x0a) {
      if (currentRowCells.length > 0) {
        // Multi-line paragraph inside a table cell
        if (buf.length > 0) buf += "\n";
      } else {
        flushTable();
        const text = buf.trim();
        if (text.length > 0) {
          blocks.push({ type: "paragraph", text });
          plainLines.push(text);
        }
        buf = "";
      }
    } else if (ch >= 0x20 || ch === 0x09) {
      buf += cleaned[i];
    }
  }

  if (currentRowCells.length > 0) {
    if (buf.trim().length > 0) currentRowCells.push(buf.trim());
    currentTableRows.push(currentRowCells);
    buf = "";
  }
  flushTable();
  if (buf.trim().length > 0) {
    blocks.push({ type: "paragraph", text: buf.trim() });
    plainLines.push(buf.trim());
  }

  return {
    blocks,
    plainText: plainLines.join("\n"),
  };
}

function extractMsDocTextViaCfb(bytes: Uint8Array): string | null {
  try {
    const cfbApi =
      XLSX.CFB ??
      (XLSX as unknown as { default?: { CFB?: typeof XLSX.CFB } }).default?.CFB;
    if (!cfbApi) return null;
    const cfb = cfbApi.read(bytes, { type: "array" });
    const wordEntry = cfbApi.find(cfb, "WordDocument");
    if (!wordEntry || !wordEntry.content || wordEntry.content.length < 0x1b0) {
      return null;
    }
    const wd = Uint8Array.from(wordEntry.content);
    const wdView = new DataView(wd.buffer, wd.byteOffset, wd.byteLength);

    // FIB base: wIdent should be 0xA5EC for Word 97-2003
    const flags = wdView.getUint16(0x000a, true);
    const tableName = (flags & 0x0200) !== 0 ? "1Table" : "0Table";
    const tableEntry = cfbApi.find(cfb, tableName);
    if (!tableEntry || !tableEntry.content) {
      return null;
    }
    const tbl = Uint8Array.from(tableEntry.content);
    const tblView = new DataView(tbl.buffer, tbl.byteOffset, tbl.byteLength);

    // ccpText is at offset 0x004C in FibRgLw97
    const ccpText = wdView.getUint32(0x004c, true);
    // fcClx / lcbClx are at offset 0x01A2 / 0x01A6 in FibRgFcLcb97
    const fcClx = wdView.getUint32(0x01a2, true);
    const lcbClx = wdView.getUint32(0x01a6, true);
    if (lcbClx === 0 || fcClx + lcbClx > tbl.length) {
      return null;
    }

    // Walk Clx: skip 0x01 (Grpprl) entries until 0x02 (Pcdt)
    let pos = fcClx;
    const clxEnd = fcClx + lcbClx;
    while (pos < clxEnd && tbl[pos] === 0x01) {
      if (pos + 3 > clxEnd) return null;
      const cbGrpprl = tblView.getUint16(pos + 1, true);
      pos += 3 + cbGrpprl;
    }
    if (pos >= clxEnd || tbl[pos] !== 0x02 || pos + 5 > clxEnd) {
      return null;
    }

    const lcbPcd = tblView.getUint32(pos + 1, true);
    const plcStart = pos + 5;
    if (lcbPcd < 12 || plcStart + lcbPcd > tbl.length) {
      return null;
    }

    // PlcPcd layout: (n + 1) * 4-byte CPs followed by n * 8-byte Pcd descriptors
    const pieceCount = Math.floor((lcbPcd - 4) / 12);
    const pcdBase = plcStart + (pieceCount + 1) * 4;

    let fullText = "";
    for (let i = 0; i < pieceCount; i += 1) {
      const cpStart = tblView.getUint32(plcStart + i * 4, true);
      const cpEnd = tblView.getUint32(plcStart + (i + 1) * 4, true);
      if (cpEnd <= cpStart) continue;
      const charLen = cpEnd - cpStart;

      // Each Pcd is 8 bytes; fcCompressed is uint32 at offset +2
      const pcdOff = pcdBase + i * 8;
      if (pcdOff + 6 > tbl.length) break;
      const fcCompressed = tblView.getUint32(pcdOff + 2, true);
      const isCompressed = (fcCompressed & 0x40000000) !== 0;
      const fc = fcCompressed & 0x3fffffff;

      if (isCompressed) {
        fullText += decodeCp1252(wd, fc >>> 1, charLen);
      } else {
        fullText += decodeUtf16Le(wd, fc, charLen);
      }

      if (ccpText > 0 && fullText.length >= ccpText) {
        break;
      }
    }

    if (ccpText > 0 && fullText.length > ccpText) {
      return fullText.slice(0, ccpText);
    }
    return fullText;
  } catch {
    return null;
  }
}

function parseRtfFallback(bytes: Uint8Array): ParsedLegacyDoc {
  const raw = new TextDecoder("utf-8", { fatal: false }).decode(bytes);
  const text = raw
    .replace(/\\par[d]?/g, "\n")
    .replace(/\\line/g, "\n")
    .replace(/\\'[0-9a-fA-F]{2}/g, "")
    .replace(/\\[a-zA-Z]+-?\d*\s?/g, "")
    .replace(/[{}]/g, "")
    .trim();
  const lines = text
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter(Boolean);
  return {
    blocks: lines.map((l) => ({ type: "paragraph", text: l })),
    plainText: lines.join("\n"),
  };
}

function parseHtmlFallback(bytes: Uint8Array): ParsedLegacyDoc {
  const raw = new TextDecoder("utf-8", { fatal: false }).decode(bytes);
  const text = raw
    .replace(/<style[\s\S]*?<\/style>/gi, "")
    .replace(/<script[\s\S]*?<\/script>/gi, "")
    .replace(/<\/(p|div|tr|li|h[1-6]|br)\s*>/gi, "\n")
    .replace(/<[^>]+>/g, " ")
    .replace(/&nbsp;/gi, " ")
    .replace(/&amp;/gi, "&")
    .replace(/&lt;/gi, "<")
    .replace(/&gt;/gi, ">");
  const lines = text
    .split(/\r?\n/)
    .map((l) => l.replace(/\s+/g, " ").trim())
    .filter(Boolean);
  return {
    blocks: lines.map((l) => ({ type: "paragraph", text: l })),
    plainText: lines.join("\n"),
  };
}

export function parseLegacyDocBytes(bytes: Uint8Array): ParsedLegacyDoc {
  // 1. RTF disguised as .doc
  if (
    bytes.length >= 5 &&
    bytes[0] === 0x7b &&
    bytes[1] === 0x5c &&
    bytes[2] === 0x72 &&
    bytes[3] === 0x74 &&
    bytes[4] === 0x66
  ) {
    return parseRtfFallback(bytes);
  }

  // 2. HTML disguised as .doc
  const head = new TextDecoder("utf-8", { fatal: false })
    .decode(bytes.subarray(0, Math.min(512, bytes.length)))
    .toLowerCase();
  if (head.includes("<html") || head.includes("<body") || head.includes("<!doctype")) {
    return parseHtmlFallback(bytes);
  }

  // 3. True OLE2 MS-DOC via Piece Table (PlcPcd)
  const extracted = extractMsDocTextViaCfb(bytes);
  if (extracted && extracted.trim().length > 0) {
    return buildBlocksFromWordStream(extracted);
  }

  return {
    blocks: [{ type: "paragraph", text: "未能解析该旧版 .doc 正文，请点击右上角「原件」打开。" }],
    plainText: "",
  };
}
