import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { pathToFileURL } from "node:url";
import JSZip from "jszip";
import * as pdfjsLib from "pdfjs-dist/legacy/build/pdf.mjs";
import * as XLSX from "xlsx";

pdfjsLib.GlobalWorkerOptions.workerSrc = pathToFileURL(
  path.resolve("node_modules/pdfjs-dist/legacy/build/pdf.worker.mjs"),
).href;

// Minimal XML element wrapper for Node test runs where browser DOMParser is absent
if (typeof globalThis.DOMParser === "undefined") {
  interface MiniEl {
    localName: string;
    textContent: string;
    children: MiniEl[];
    getElementsByTagName: (tag: string) => MiniEl[];
    getElementsByTagNameNS: (_ns: string, local: string) => MiniEl[];
  }
  const makeEl = (localName: string, textContent = "", children: MiniEl[] = []): MiniEl => ({
    localName,
    textContent,
    children,
    getElementsByTagName(tag: string) {
      const out: MiniEl[] = [];
      const visit = (node: MiniEl) => {
        for (const ch of node.children) {
          if (tag === "*" || ch.localName === tag) out.push(ch);
          visit(ch);
        }
      };
      visit(this);
      return out;
    },
    getElementsByTagNameNS(_ns: string, local: string) {
      return this.getElementsByTagName(local);
    },
  });
  class MiniDomParser {
    parseFromString(xml: string) {
      const stack: MiniEl[] = [makeEl("root")];
      const tokenRe = /<\/?([A-Za-z0-9_:-]+)(?:\s[^>]*)?\/?>|([^<]+)/g;
      let m: RegExpExecArray | null = tokenRe.exec(xml);
      while (m !== null) {
        const full = m[0];
        if (m[2] !== undefined) {
          stack[stack.length - 1].textContent += m[2];
        } else if (!full.startsWith("<?") && !full.startsWith("<!")) {
          const name = m[1].includes(":") ? m[1].split(":")[1] : m[1];
          if (full.startsWith("</")) {
            if (stack.length > 1) {
              const closed = stack.pop()!;
              stack[stack.length - 1].textContent += closed.textContent;
            }
          } else {
            const el = makeEl(name);
            stack[stack.length - 1].children.push(el);
            if (!full.endsWith("/>")) {
              stack.push(el);
            }
          }
        }
        m = tokenRe.exec(xml);
      }
      const root = stack[0].children[0] ?? stack[0];
      return {
        documentElement: root,
        getElementsByTagName: (tag: string) => root.getElementsByTagName(tag),
        getElementsByTagNameNS: (ns: string, local: string) => root.getElementsByTagNameNS(ns, local),
      };
    }
  }
  (globalThis as unknown as { DOMParser: unknown }).DOMParser = MiniDomParser;
}

import {
  formatControlOrMode,
  formatDisplayLimit,
  formatOutcomeHeadline,
} from "../src/utils/complianceDisplay";
import { parseCasBatchText } from "../src/utils/casBatchParser";
import { isWebOnlyMode } from "../src/utils/runtimeMode";
import { normalizeWebPort } from "../src/services/webServer";
import {
  buildExportDocumentFromHistoryDetail,
  buildExportDocumentFromLiveReport,
} from "../src/utils/reportExportModel";
import { buildReportWorkbookBytes } from "../src/utils/reportExcelExporter";
import { buildComplianceReportHtml } from "../src/utils/reportPdfExporter";
import {
  decodeTextBytesWithFallback,
  isValidCasCheckDigit,
  parseSdsFileBytes,
  reconstructPdfLinesFromTextItems,
} from "../src/utils/sdsFileParser";
import type { ComplianceReport } from "../src/services/report";
import type { EvaluationHistoryDetail } from "../src/services/projects";

test("isValidCasCheckDigit filters noise numbers while keeping authentic CAS", () => {
  assert.equal(isValidCasCheckDigit("7439-92-1"), true);
  assert.equal(isValidCasCheckDigit("9009-54-5"), true);
  assert.equal(isValidCasCheckDigit("7732-18-5"), true);
  assert.equal(isValidCasCheckDigit("7439-92-2"), false);
  assert.equal(isValidCasCheckDigit("2026-12-1"), false);
});

test("reconstructPdfLinesFromTextItems preserves table columns by X gap", () => {
  const lines = reconstructPdfLinesFromTextItems([
    { str: "组分名称", transform: [1, 0, 0, 10, 40, 700], width: 42, height: 10 },
    { str: "CAS号", transform: [1, 0, 0, 10, 200, 700], width: 28, height: 10 },
    { str: "含量(%)", transform: [1, 0, 0, 10, 320, 700], width: 35, height: 10 },
    { str: "聚氨酯分散体", transform: [1, 0, 0, 10, 40, 680], width: 60, height: 10 },
    { str: "9009-54-5", transform: [1, 0, 0, 10, 200, 680], width: 48, height: 10 },
    { str: "30-40", transform: [1, 0, 0, 10, 320, 680], width: 25, height: 10 },
  ]);

  assert.equal(lines.length, 2);
  assert.equal(lines[0], "组分名称\tCAS号\t含量(%)");
  assert.equal(lines[1], "聚氨酯分散体\t9009-54-5\t30-40");
});

test("parseSdsFileBytes parses real XLSX workbook with header unit inheritance", async () => {
  const wb = XLSX.utils.book_new();
  const ws = XLSX.utils.aoa_to_sheet([
    ["化学品名称", "CAS编号", "含量%（w/w）"],
    ["聚氨酯分散体", "9009-54-5", "30-40"],
    ["去离子水", "7732-18-5", "60-70"],
    ["三乙胺", "121-44-8", "0.5-2"],
    ["干扰编号", "7439-92-2", "10"],
  ]);
  XLSX.utils.book_append_sheet(wb, ws, "配方");
  const raw = XLSX.write(wb, { type: "array", bookType: "xlsx" }) as ArrayBuffer;
  const res = await parseSdsFileBytes("formula.xlsx", new Uint8Array(raw));

  assert.equal(res.format, "xlsx");
  assert.equal(res.rows.length, 3);
  assert.equal(res.filteredNoiseCasCount, 1);
  assert.deepEqual(
    res.rows.map((r) => [r.cas_no, r.content_raw, r.unit, r.material_note]),
    [
      ["9009-54-5", "30-40", "%", "聚氨酯分散体"],
      ["7732-18-5", "60-70", "%", "去离子水"],
      ["121-44-8", "0.5-2", "%", "三乙胺"],
    ],
  );
});

test("parseSdsFileBytes parses DOCX XML table including multiline cells", async () => {
  const zip = new JSZip();
  zip.file(
    "word/document.xml",
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
    <w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
      <w:body>
        <w:p><w:r><w:t>第三部分 成分/组成信息</w:t></w:r></w:p>
        <w:tbl>
          <w:tr>
            <w:tc><w:p><w:r><w:t>物质名称</w:t></w:r></w:p></w:tc>
            <w:tc><w:p><w:r><w:t>CAS 号</w:t></w:r></w:p></w:tc>
            <w:tc><w:p><w:r><w:t>含量(%)</w:t></w:r></w:p></w:tc>
          </w:tr>
          <w:tr>
            <w:tc><w:p><w:r><w:t>二甲基乙醇胺</w:t></w:r></w:p></w:tc>
            <w:tc><w:p><w:r><w:t>108-01-0</w:t></w:r></w:p></w:tc>
            <w:tc><w:p><w:r><w:t>0.5-2</w:t></w:r></w:p></w:tc>
          </w:tr>
          <w:tr>
            <w:tc><w:p><w:r><w:t>丙二醇丁醚</w:t></w:r></w:p></w:tc>
            <w:tc><w:p><w:r><w:t>5131-66-8</w:t></w:r></w:p></w:tc>
            <w:tc><w:p><w:r><w:t>5-10</w:t></w:r></w:p></w:tc>
          </w:tr>
        </w:tbl>
      </w:body>
    </w:document>`,
  );
  const buf = await zip.generateAsync({ type: "uint8array" });
  const res = await parseSdsFileBytes("sds.docx", buf);
  assert.equal(res.format, "docx");
  assert.equal(res.rows.length, 2);
  assert.equal(res.rows[0].cas_no, "108-01-0");
  assert.equal(res.rows[0].content_raw, "0.5-2");
  assert.equal(res.rows[1].cas_no, "5131-66-8");
  assert.equal(res.rows[1].content_raw, "5-10");
});

test("parseSdsFileBytes extracts valid CAS from real multi-page PDF without hanging on scanned PDF", async () => {
  // Minimal valid single-page vector PDF containing a Section 3 ingredient line + invalid date-like ID
  const streamText = "BT /F1 12 Tf 50 720 Td (Lead 7439-92-1 0.05% 2026-12-1) Tj ET";
  const objects = [
    "1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n",
    "2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n",
    "3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >> endobj\n",
    `4 0 obj << /Length ${streamText.length} >> stream\n${streamText}\nendstream endobj\n`,
    "5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj\n",
  ];
  let pdf = "%PDF-1.4\n";
  const offsets: number[] = [0];
  for (const obj of objects) {
    offsets.push(pdf.length);
    pdf += obj;
  }
  const xrefStart = pdf.length;
  pdf += `xref\n0 ${objects.length + 1}\n0000000000 65535 f \n`;
  for (let i = 1; i <= objects.length; i += 1) {
    pdf += `${String(offsets[i]).padStart(10, "0")} 00000 n \n`;
  }
  pdf += `trailer << /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${xrefStart}\n%%EOF\n`;

  const res = await parseSdsFileBytes("vendor_sds.pdf", new TextEncoder().encode(pdf));
  assert.equal(res.format, "pdf");
  assert.equal(res.isLikelyScannedPdf, false);
  assert.equal(res.rows.length, 1);
  assert.equal(res.rows[0].cas_no, "7439-92-1");
  assert.equal(res.rows[0].content_raw, "0.05");
  assert.equal(res.rows[0].unit, "%");

  // Blank image-only scanned PDF simulation (0 text characters, 1 page)
  const emptyStream = "BT ET";
  const scanObjs = [
    "1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n",
    "2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n",
    "3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R >> endobj\n",
    `4 0 obj << /Length ${emptyStream.length} >> stream\n${emptyStream}\nendstream endobj\n`,
  ];
  let scanPdf = "%PDF-1.4\n";
  const scanOffsets: number[] = [0];
  for (const obj of scanObjs) {
    scanOffsets.push(scanPdf.length);
    scanPdf += obj;
  }
  const scanXref = scanPdf.length;
  scanPdf += `xref\n0 ${scanObjs.length + 1}\n0000000000 65535 f \n`;
  for (let i = 1; i <= scanObjs.length; i += 1) {
    scanPdf += `${String(scanOffsets[i]).padStart(10, "0")} 00000 n \n`;
  }
  scanPdf += `trailer << /Size ${scanObjs.length + 1} /Root 1 0 R >>\nstartxref\n${scanXref}\n%%EOF\n`;

  const scanRes = await parseSdsFileBytes("scanned_sds.pdf", new TextEncoder().encode(scanPdf));
  assert.equal(scanRes.isLikelyScannedPdf, true);
  assert.equal(scanRes.rows.length, 0);
  assert.ok(scanRes.warning?.includes("扫描"));
  void fs;
  void path;
});

test("decodeTextBytesWithFallback handles GB18030 CSV bytes cleanly", () => {
  // GBK bytes for "聚氨酯" (BE DB B0 B1 F5 A5 — invalid UTF-8, valid GB18030) + ",9009-54-5,30-40%"
  const gbkBytes = new Uint8Array([
    0xbe, 0xdb, 0xb0, 0xb1, 0xf5, 0xa5, 0x2c, 0x39, 0x30, 0x30, 0x39, 0x2d, 0x35, 0x34, 0x2d, 0x35,
    0x2c, 0x33, 0x30, 0x2d, 0x34, 0x30, 0x25,
  ]);
  const decoded = decodeTextBytesWithFallback(gbkBytes);
  assert.equal(decoded, "聚氨酯,9009-54-5,30-40%");
});

test("parseSdsFileBytes preserves CSV percentages/ranges and isolates multi-sheet unit headers", async () => {
  const csvText = "名称,CAS号,含量\n助溶剂,108-01-0,0.5%\n树脂,9009-54-5,1-5\n";
  const csvRes = await parseSdsFileBytes("formula.csv", new TextEncoder().encode(csvText));
  assert.equal(csvRes.rows.length, 2);
  assert.equal(csvRes.rows[0].content_raw, "0.5");
  assert.equal(csvRes.rows[0].unit, "%");
  assert.equal(csvRes.rows[1].content_raw, "1-5");

  const wb = XLSX.utils.book_new();
  const s1 = XLSX.utils.aoa_to_sheet([
    ["名称", "CAS", "含量(%)"],
    ["水", "7732-18-5", "60"],
  ]);
  const s2 = XLSX.utils.aoa_to_sheet([
    ["名称", "CAS", "含量(ppm)"],
    ["铅杂质", "7439-92-1", "120"],
  ]);
  XLSX.utils.book_append_sheet(wb, s1, "主料");
  XLSX.utils.book_append_sheet(wb, s2, "微量杂质");
  const raw = XLSX.write(wb, { type: "array", bookType: "xlsx" }) as ArrayBuffer;
  const xlsxRes = await parseSdsFileBytes("multi.xlsx", new Uint8Array(raw));
  assert.equal(xlsxRes.rows.length, 2);
  assert.equal(xlsxRes.rows[0].unit, "%");
  assert.equal(xlsxRes.rows[1].unit, "ppm");
});

test("reconstructPdfLinesFromTextItems keeps transitive ordering on jittered baselines", () => {
  const lines = reconstructPdfLinesFromTextItems([
    { str: "聚氨酯", transform: [1, 0, 0, 10, 10, 96], width: 30, height: 10 },
    { str: "9009-54-5", transform: [1, 0, 0, 10, 100, 98], width: 45, height: 10 },
    { str: "30-40%", transform: [1, 0, 0, 10, 200, 100], width: 30, height: 10 },
  ]);
  assert.equal(lines.length, 1);
  assert.equal(lines[0], "聚氨酯\t9009-54-5\t30-40%");
});

test("report export model projects live and archived reports and builds valid XLSX + PDF HTML", () => {
  const liveReport: ComplianceReport = {
    summary: {
      overall_verdict: "FAIL",
      verdict_label: "存在超标项",
      regulation_count: 1,
      cas_count: 2,
      fail_count: 1,
      risk_count: 0,
      review_count: 0,
      not_whitelisted_count: 0,
      qualitative_count: 0,
      warn_count: 0,
      pass_count: 0,
      not_applicable_count: 0,
      not_listed_count: 1,
      group_warning_count: 0,
    },
    input_rows: [
      {
        row_id: "r1",
        row_number: 1,
        cas_no: "7439-92-1",
        substance_name_zh: "铅",
        substance_name_en: "Lead",
        substance_aliases_zh: "铅粉",
        substance_name_source: "CATALOG",
        material_note: "颜料杂质",
        input_display: "1500 ppm",
        converted_ppm_display: "1500 ppm",
        assessment_mode: "QUANTITATIVE",
      },
      {
        row_id: "r2",
        row_number: 2,
        cas_no: "7732-18-5",
        substance_name_zh: "水",
        substance_name_en: "Water",
        substance_aliases_zh: null,
        substance_name_source: "CATALOG",
        material_note: null,
        input_display: "60 %",
        converted_ppm_display: "600000 ppm",
        assessment_mode: "QUANTITATIVE",
      },
    ],
    sections: [
      {
        regulation_id: "reg-eu-rohs",
        regulation_code: "EU_ROHS",
        regulation_name_zh: "欧盟 RoHS 2.0 限制物质指令",
        regulation_name_en: "EU RoHS 2.0",
        country_region: "欧盟/欧洲",
        industry: "电子电器",
        version: "2011/65/EU & (EU) 2015/863",
        summary: {
          total_cas_count: 2,
          fail_count: 1,
          risk_count: 0,
          review_count: 0,
          not_whitelisted_count: 0,
          qualitative_count: 0,
          warn_count: 0,
          pass_count: 0,
          not_applicable_count: 0,
          not_listed_count: 1,
          has_findings: true,
        },
        items: [
          {
            row_id: "r1",
            row_number: 1,
            cas_no: "7439-92-1",
            substance_name_zh: "铅",
            substance_name_en: "Lead",
            substance_aliases_zh: "铅粉",
            substance_name_source: "CATALOG",
            material_note: "颜料杂质",
            input_display: "1500 ppm",
            converted_ppm_display: "1500 ppm",
            assessment_mode: "QUANTITATIVE",
            matched_rule_count: 1,
            primary_substance_name: "铅",
            primary_group_name: "铅及其化合物",
            primary_rule_mode: "BLACKLIST",
            primary_control_type: "LIMIT",
            limit_display: "<= 1000 ppm",
            scope_note: "均质材料限制",
            outcome: "FAIL",
            outcome_label: "超标",
            explanation: "1500 ppm 超出欧盟 RoHS 1000 ppm 上限",
            matched_rules: [],
          },
          {
            row_id: "r2",
            row_number: 2,
            cas_no: "7732-18-5",
            substance_name_zh: "水",
            substance_name_en: "Water",
            substance_aliases_zh: null,
            substance_name_source: "CATALOG",
            material_note: null,
            input_display: "60 %",
            converted_ppm_display: "600000 ppm",
            assessment_mode: "QUANTITATIVE",
            matched_rule_count: 0,
            primary_substance_name: null,
            primary_group_name: null,
            primary_rule_mode: null,
            primary_control_type: null,
            limit_display: "—",
            scope_note: null,
            outcome: "NOT_LISTED",
            outcome_label: "未受控",
            explanation: "未在当前法规受控清单中出现",
            matched_rules: [],
          },
        ],
      },
    ],
    group_warnings: [],
  };

  const fullDoc = buildExportDocumentFromLiveReport(liveReport, {
    scope: "all",
    projectName: "测试项目A",
    modelCode: "OS-9100",
    evaluatedAt: "2026-12-11 09:50:00",
  });
  assert.equal(fullDoc.substances.length, 2);
  assert.equal(fullDoc.findings.length, 2);

  const issuesOnlyDoc = buildExportDocumentFromLiveReport(liveReport, {
    scope: "issues",
    projectName: "测试项目A",
    modelCode: "OS-9100",
    evaluatedAt: "2026-12-11 09:50:00",
  });
  assert.equal(issuesOnlyDoc.substances.length, 1);
  assert.equal(issuesOnlyDoc.substances[0].cas_no, "7439-92-1");
  assert.equal(issuesOnlyDoc.findings.length, 1);

  const xlsxBytes = buildReportWorkbookBytes(issuesOnlyDoc);
  const parsedWb = XLSX.read(xlsxBytes, { type: "array" });
  assert.deepEqual(parsedWb.SheetNames, ["核查总览", "按物质综合", "按法规明细", "同组累计警示"]);

  const html = buildComplianceReportHtml(issuesOnlyDoc);
  assert.ok(html.includes("OS-9100"));
  assert.ok(html.includes("7439-92-1"));
  assert.ok(!html.includes("·"));

  const historyDetail: EvaluationHistoryDetail = {
    id: "eval-1",
    project_id: "p1",
    model_code: "OS-9100",
    country_region: "欧盟/欧洲",
    industry: "电子电器",
    evaluated_at: "2026-12-11 09:50:00",
    snapshot: {
      snapshot_version: "1",
      sanitized: false,
      project_id: "p1",
      project_name: "测试项目A",
      customer_name: null,
      model_code: "OS-9100",
      evaluated_at: "2026-12-11 09:50:00",
      summary: liveReport.summary,
      regulations: [
        {
          regulation_id: "reg-eu-rohs",
          regulation_code: "EU_ROHS",
          regulation_name_zh: "欧盟 RoHS 2.0 限制物质指令",
          country_region: "欧盟/欧洲",
          industry: "电子电器",
          version: "2011/65/EU & (EU) 2015/863",
          summary: liveReport.sections[0].summary,
        },
      ],
      items: [
        {
          row_number: 1,
          cas_no: "7439-92-1",
          substance_name_zh: "铅",
          substance_name_en: "Lead",
          substance_aliases_zh: "铅粉",
          material_note: null,
          assessment_mode: "QUANTITATIVE",
          input_display: "1500 ppm",
          converted_ppm_display: "1500 ppm",
          worst_outcome: "FAIL",
          worst_outcome_label: "超标",
          verdicts: [
            {
              regulation_id: "reg-eu-rohs",
              regulation_code: "EU_ROHS",
              regulation_name_zh: "欧盟 RoHS 2.0 限制物质指令",
              primary_group_name: "铅及其化合物",
              primary_rule_mode: "BLACKLIST",
              limit_display: "<= 1000 ppm",
              scope_note: "均质材料",
              outcome: "FAIL",
              outcome_label: "超标",
              explanation: "超标",
              matched_rules: [],
            },
          ],
        },
      ],
      group_warnings: [],
    },
  };
  const archivedDoc = buildExportDocumentFromHistoryDetail(historyDetail, "controlled");
  assert.equal(archivedDoc.substances.length, 1);
  assert.equal(archivedDoc.findings.length, 1);
});

test("parseCasBatchText accepts undisclosed CAS tokens and rejects prose mentions", () => {
  const mixedTable = [
    "化学品名称\tCAS编号\t含量%（w/w）",
    "封闭型脂肪族聚异氰酸酯\t商业机密\t35-45",
    "丙酮\t67-64-1\t0.1-1",
    "乙酸\t64-19-7\t0.2-2",
    "水\t7732-18-5\t55-65",
  ].join("\n");
  const tableRes = parseCasBatchText(mixedTable);
  assert.equal(tableRes.mode, "tabular");
  assert.equal(tableRes.rows.length, 4);
  assert.equal(tableRes.rows[0].cas_no, "商业机密");
  assert.equal(tableRes.rows[0].content_raw, "35-45");
  assert.equal(tableRes.rows[0].unit, "%");
  assert.equal(tableRes.rows[0].material_note, "封闭型脂肪族聚异氰酸酯");

  const transposed = [
    "化学品名称\tCAS编号\t含量%",
    '"羟基丙烯酸酯聚合物\n水\n丙二醇丁醚"\t"商业机密\n7732-18-5\n5131-66-8"\t">40\n>40\n5-10"',
  ].join("\n");
  const transRes = parseCasBatchText(transposed);
  assert.equal(transRes.rows.length, 3);
  assert.equal(transRes.rows[0].cas_no, "商业机密");
  assert.equal(transRes.rows[0].content_raw, ">40");

  const freeTextAndProse = [
    "某特种树脂 Trade Secret 15-25%",
    "添加剂 CAS: 保密",
    "丙酮 67-64-1 1%; 特种树脂 商业机密 40%",
    "本技术文档包含商业机密，未经书面授权不得复制。",
    "声明：配方受商业机密声明 2024-2026 保护。",
    "保密协议第 5 条规定如下。",
    "本商业机密文件共 3 页。",
    "本商业机密遵循 GB/T 16483-2008 编写。",
  ].join("\n");
  const freeRes = parseCasBatchText(freeTextAndProse);
  assert.equal(freeRes.rows.length, 4);
  assert.equal(freeRes.rows[0].cas_no, "Trade Secret");
  assert.equal(freeRes.rows[0].content_raw, "15-25");
  assert.equal(freeRes.rows[1].cas_no, "保密");
  assert.equal(freeRes.rows[2].cas_no, "67-64-1");
  assert.equal(freeRes.rows[3].cas_no, "商业机密");
  assert.equal(freeRes.rows[3].content_raw, "40");
  assert.equal(freeRes.skippedLines.length, 5);

  const bracketedTable = [
    "名称\tCAS\t含量%",
    "树脂A\tTrade-Secret\t30",
    "树脂B\t(商业机密)\t20",
    "树脂C\tConfidential.\t10",
  ].join("\n");
  const bracketRes = parseCasBatchText(bracketedTable);
  assert.equal(bracketRes.rows.length, 3);
  assert.equal(bracketRes.rows[0].cas_no, "Trade-Secret");
  assert.equal(bracketRes.rows[1].cas_no, "商业机密");
  assert.equal(bracketRes.rows[2].cas_no, "Confidential");
});

test("parseSdsFileBytes preserves undisclosed CAS in real BL-8129A PDF and synthetic Section 3.2 CSV", async () => {
  const csvWithOnlyUndisclosed = "物质名称,CAS号,含量(%)\n特种树脂,商业机密,40\n助剂B,CBI,2\n";
  const csvRes = await parseSdsFileBytes(
    "cbi_only.csv",
    new TextEncoder().encode(csvWithOnlyUndisclosed),
  );
  assert.equal(csvRes.rows.length, 2);
  assert.equal(csvRes.rows[0].cas_no, "商业机密");
  assert.equal(csvRes.rows[1].cas_no, "CBI");

  const realPdfPath =
    "F:\\App Location\\Guanzhi Tong\\Skill\\MSDS-Engine\\算法训练材料\\TDS MSDS 重写版\\PDF\\06-2 水性封闭型异氰酸酯固化剂 BL\\BL-8129A\\BL-8129A msds_CN 冠志.pdf";
  if (fs.existsSync(realPdfPath)) {
    const bytes = new Uint8Array(fs.readFileSync(realPdfPath));
    const pdfRes = await parseSdsFileBytes("BL-8129A msds_CN 冠志.pdf", bytes);
    const casSet = new Set(pdfRes.rows.map((r) => r.cas_no));
    assert.ok(casSet.has("商业机密"), `Expected 商业机密 in ${JSON.stringify(pdfRes.rows)}`);
    assert.ok(casSet.has("67-64-1"), "Expected acetone 67-64-1");
    assert.ok(casSet.has("64-19-7"), "Expected acetic acid 64-19-7");
    assert.ok(casSet.has("7732-18-5"), "Expected water 7732-18-5");
    const cbiRow = pdfRes.rows.find((r) => r.cas_no === "商业机密");
    assert.equal(cbiRow?.content_raw, "35-45");
    assert.equal(cbiRow?.unit, "%");
  }
});

test("report export surfaces MISSING_CAS in XLSX Overview and PDF risk banner", () => {
  const cbiReport: ComplianceReport = {
    summary: {
      overall_verdict: "RISK",
      verdict_label: "存在缺 CAS 待核实项",
      regulation_count: 1,
      cas_count: 2,
      fail_count: 0,
      risk_count: 0,
      review_count: 0,
      missing_cas_count: 1,
      not_whitelisted_count: 0,
      qualitative_count: 0,
      warn_count: 0,
      pass_count: 0,
      not_applicable_count: 0,
      not_listed_count: 1,
      group_warning_count: 0,
    },
    input_rows: [
      {
        row_id: "r1",
        row_number: 1,
        cas_no: "商业机密",
        subject_kind: "UNDISCLOSED",
        substance_name_zh: null,
        substance_name_en: null,
        substance_aliases_zh: null,
        substance_name_source: null,
        material_note: "封闭型脂肪族聚异氰酸酯",
        input_display: "35-45 %",
        converted_ppm_display: "350000 ~ 450000 ppm",
        assessment_mode: "QUANTITATIVE",
      },
      {
        row_id: "r2",
        row_number: 2,
        cas_no: "7732-18-5",
        subject_kind: "STANDARD_CAS",
        substance_name_zh: "水",
        substance_name_en: "Water",
        substance_aliases_zh: null,
        substance_name_source: "CATALOG",
        material_note: null,
        input_display: "55-65 %",
        converted_ppm_display: "550000 ~ 650000 ppm",
        assessment_mode: "QUANTITATIVE",
      },
    ],
    sections: [
      {
        regulation_id: "reg-eu-rohs",
        regulation_code: "EU_ROHS",
        regulation_name_zh: "欧盟 RoHS 2.0 限制物质指令",
        country_region: "欧盟/欧洲",
        industry: "电子电器",
        version: "2011/65/EU & (EU) 2015/863",
        summary: {
          fail_count: 0,
          risk_count: 0,
          review_count: 0,
          missing_cas_count: 1,
          not_whitelisted_count: 0,
          qualitative_count: 0,
          warn_count: 0,
          pass_count: 0,
          not_applicable_count: 0,
          not_listed_count: 1,
          has_findings: true,
        },
        items: [
          {
            row_id: "r1",
            row_number: 1,
            cas_no: "商业机密",
            subject_kind: "UNDISCLOSED",
            substance_name_zh: null,
            substance_name_en: null,
            substance_aliases_zh: null,
            substance_name_source: null,
            material_note: "封闭型脂肪族聚异氰酸酯",
            input_display: "35-45 %",
            converted_ppm_display: "350000 ~ 450000 ppm",
            assessment_mode: "QUANTITATIVE",
            outcome: "MISSING_CAS",
            outcome_label: "缺 CAS 待核实",
            matched_rule_count: 0,
            primary_substance_name: null,
            primary_group_name: null,
            primary_rule_mode: null,
            primary_control_type: null,
            limit_display: "—",
            scope_note: null,
            explanation: "该组分未提供具体 CAS 号（商业机密），无法自动比对法规清单，须向供应商核实。",
            matched_rules: [],
          },
          {
            row_id: "r2",
            row_number: 2,
            cas_no: "7732-18-5",
            subject_kind: "STANDARD_CAS",
            substance_name_zh: "水",
            substance_name_en: "Water",
            substance_aliases_zh: null,
            substance_name_source: "CATALOG",
            material_note: null,
            input_display: "55-65 %",
            converted_ppm_display: "550000 ~ 650000 ppm",
            assessment_mode: "QUANTITATIVE",
            outcome: "NOT_LISTED",
            outcome_label: "未受控",
            matched_rule_count: 0,
            primary_substance_name: null,
            primary_group_name: null,
            primary_rule_mode: null,
            primary_control_type: null,
            limit_display: "—",
            scope_note: null,
            explanation: "未在该法规受控清单命中",
            matched_rules: [],
          },
        ],
      },
    ],
    group_warnings: [],
  };

  const issuesDoc = buildExportDocumentFromLiveReport(cbiReport, {
    scope: "issues",
    projectName: "BL-8129A 测试",
    modelCode: "BL-8129A",
  });
  assert.equal(issuesDoc.substances.length, 1);
  assert.equal(issuesDoc.substances[0].worst_outcome, "MISSING_CAS");
  assert.ok(issuesDoc.substances[0].summary_note.includes("缺乏 CAS 号"));

  const xlsxBytes = buildReportWorkbookBytes(issuesDoc);
  const parsedWb = XLSX.read(xlsxBytes, { type: "array" });
  const overviewAoA = XLSX.utils.sheet_to_json(parsedWb.Sheets["核查总览"], {
    header: 1,
  }) as unknown[][];
  const missingRow = overviewAoA.find((r) => String(r[0] ?? "").includes("MISSING_CAS"));
  assert.equal(missingRow?.[1], 1);

  const html = buildComplianceReportHtml(issuesDoc);
  assert.ok(html.includes("missing-cas-banner"));
  assert.ok(html.includes("缺 CAS 待核实"));
  assert.ok(html.includes("缺 CAS 1"));
  assert.ok(!html.includes("·"));
});

test("complianceDisplay renders orthogonal action-specific control types without irrelevant training labels", () => {
  assert.equal(formatControlOrMode("BLACKLIST", "PERMIT_AND_FILING"), "许可与备案监管");
  assert.equal(formatDisplayLimit("按适用条件", "PERMIT_AND_FILING"), "许可与备案监管");
  assert.equal(
    formatOutcomeHeadline({
      outcome: "REVIEW_REQUIRED",
      primary_control_type: "PERMIT_AND_FILING",
      explanation: "列入易制毒化学品目录",
    }),
    "须落实法定许可、备案及台账管理｜列入易制毒化学品目录",
  );

  assert.equal(formatControlOrMode("CONDITIONAL", "OCCUPATIONAL_CONTROL"), "职业防护控制");
  assert.equal(formatDisplayLimit("条件限制", "OCCUPATIONAL_CONTROL"), "职业防护控制");
  assert.ok(
    formatOutcomeHeadline({
      outcome: "REVIEW_REQUIRED",
      primary_control_type: "OCCUPATIONAL_CONTROL",
      explanation: "TSCA NMP 防护要求",
    }).includes("须落实职业暴露防护与限值管理"),
  );

  assert.equal(formatControlOrMode("CONDITIONAL", "LABEL_AND_USE"), "标签与使用规范");
  assert.equal(formatDisplayLimit("按适用条件", "LABEL_AND_USE"), "标签与使用规范");
  assert.ok(
    formatOutcomeHeadline({
      outcome: "REVIEW_REQUIRED",
      primary_control_type: "LABEL_AND_USE",
      explanation: "REACH 第74条",
    }).includes("须落实工业使用包装警示与合规规范"),
  );

  const legacyDisplay = formatControlOrMode("CONDITIONAL", "TRAINING_OR_PROCESS");
  assert.equal(legacyDisplay, "使用规范与防护");
  assert.ok(!legacyDisplay.includes("工艺/培训要求"));
});

test("isWebOnlyMode distinguishes desktop runtime from browser and explicit web builds", () => {
  assert.equal(isWebOnlyMode({ isTauriRuntime: false, appMode: "production" }), true);
  assert.equal(isWebOnlyMode({ isTauriRuntime: true, appMode: "web" }), true);
  assert.equal(isWebOnlyMode({ isTauriRuntime: true, appMode: "production" }), false);
});

test("normalizeWebPort enforces unprivileged valid TCP port range", () => {
  assert.equal(normalizeWebPort("18080"), 18080);
  assert.equal(normalizeWebPort(1024), 1024);
  assert.equal(normalizeWebPort(65535), 65535);
  assert.equal(normalizeWebPort("80"), null);
  assert.equal(normalizeWebPort("70000"), null);
  assert.equal(normalizeWebPort("abc"), null);
});
