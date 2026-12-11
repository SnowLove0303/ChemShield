import { isTauri } from "@tauri-apps/api/core";
import { exportHtmlToPdfFile, promptSavePath } from "../services/fileBridge";
import type { CheckOutcome } from "../services/report";
import {
  formatExportFilenameBase,
  type ReportExportDocument,
} from "./reportExportModel";

function escapeHtml(raw: string | null | undefined): string {
  return (raw ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function outcomeTone(outcome: CheckOutcome): "fail" | "warn" | "pass" | "muted" {
  if (outcome === "FAIL" || outcome === "NOT_WHITELISTED") return "fail";
  if (
    outcome === "RISK" ||
    outcome === "REVIEW_REQUIRED" ||
    outcome === "CONTROLLED_QUALITATIVE" ||
    outcome === "RESTRICTED_WARN" ||
    outcome === "MISSING_CAS"
  ) {
    return "warn";
  }
  if (outcome === "PASS") return "pass";
  return "muted";
}

export function buildComplianceReportHtml(doc: ReportExportDocument): string {
  const warnCount = doc.summary.warn_count ?? 0;
  const missingCasCount = doc.summary.missing_cas_count ?? 0;
  const reviewTotal =
    doc.summary.risk_count + doc.summary.review_count + doc.summary.not_whitelisted_count;
  const undisclosedSubstances = doc.substances.filter((s) => s.worst_outcome === "MISSING_CAS");
  const missingCasBannerHtml =
    undisclosedSubstances.length > 0
      ? `<div class="missing-cas-banner">
          <strong>缺失 CAS 号核实提示（${undisclosedSubstances.length} 项未披露组分）</strong>
          <span>${escapeHtml(
            undisclosedSubstances
              .map((s) => `第 ${s.row_number} 行（${s.cas_no}，含量 ${s.input_display}）`)
              .join("；"),
          )}：因商业机密或未披露导致缺乏 CAS 编号，系统无法对其开展法规清单比对，请向供应商索取真实 CAS 号或书面无害声明后再行确认。</span>
        </div>`
      : "";

  const substanceRowsHtml = doc.substances
    .map(
      (s) => `
      <tr>
        <td class="col-center mono">${s.row_number}</td>
        <td class="col-center mono">${escapeHtml(s.cas_no)}</td>
        <td>
          <div class="cell-main">${escapeHtml(s.substance_name_zh)}</div>
          ${s.aliases_zh ? `<div class="cell-sub">常用名：${escapeHtml(s.aliases_zh)}</div>` : ""}
        </td>
        <td class="col-center mono">
          <div>${escapeHtml(s.input_display)}</div>
          ${s.converted_ppm_display ? `<div class="cell-sub">${escapeHtml(s.converted_ppm_display)}</div>` : ""}
        </td>
        <td class="col-center"><span class="badge badge-${outcomeTone(s.worst_outcome)}">${escapeHtml(s.worst_outcome_label)}</span></td>
        <td>${escapeHtml(s.summary_note)}</td>
      </tr>`,
    )
    .join("");

  const findingRowsHtml = doc.findings
    .map(
      (f, idx) => `
      <tr>
        <td class="col-center mono">${idx + 1}</td>
        <td>
          <div class="cell-main">${escapeHtml(f.regulation_name_zh)}</div>
          <div class="cell-sub">${escapeHtml(f.country_region)} / ${escapeHtml(f.version)}</div>
        </td>
        <td class="col-center mono">${escapeHtml(f.cas_no)}</td>
        <td>${escapeHtml(f.substance_name_zh)}</td>
        <td class="col-center mono">${escapeHtml(f.input_display)}${f.converted_ppm_display ? `<div class="cell-sub">${escapeHtml(f.converted_ppm_display)}</div>` : ""}</td>
        <td class="col-center">${escapeHtml(f.limit_display)}</td>
        <td class="col-center"><span class="badge badge-${outcomeTone(f.outcome)}">${escapeHtml(f.outcome_label)}</span></td>
        <td>
          ${f.primary_group_name !== "—" ? `<div class="cell-group">${escapeHtml(f.primary_group_name)}</div>` : ""}
          <div>${escapeHtml(f.explanation)}</div>
        </td>
      </tr>`,
    )
    .join("");

  const warningsHtml =
    doc.group_warnings.length > 0
      ? `<div class="section">
          <h2>同组与重复物质累计警示（${doc.group_warnings.length} 项）</h2>
          <table>
            <thead>
              <tr>
                <th style="width:24%">法规名称</th>
                <th style="width:20%">警示分组</th>
                <th style="width:16%">涉及 CAS</th>
                <th style="width:12%">合并 / 限值</th>
                <th style="width:8%">结论</th>
                <th style="width:20%">说明</th>
              </tr>
            </thead>
            <tbody>
              ${doc.group_warnings
                .map(
                  (w) => `<tr>
                    <td>${escapeHtml(w.regulation_name_zh)}</td>
                    <td>${escapeHtml(w.label)}</td>
                    <td class="mono">${escapeHtml(w.cas_list.join("、"))}</td>
                    <td class="col-center mono">${escapeHtml(w.combined_ppm_display)} / ${escapeHtml(w.limit_display)}</td>
                    <td class="col-center"><span class="badge badge-${outcomeTone(w.outcome)}">${escapeHtml(w.outcome_label)}</span></td>
                    <td>${escapeHtml(w.message)}</td>
                  </tr>`,
                )
                .join("")}
            </tbody>
          </table>
        </div>`
      : "";

  return `<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8" />
<title>${escapeHtml(doc.meta.modelCode)} 合规核查报告</title>
<style>
  @page { size: A4 landscape; margin: 11mm 12mm; }
  * { box-sizing: border-box; }
  body {
    margin: 0;
    font-family: "Microsoft YaHei", "Noto Sans SC", "PingFang SC", sans-serif;
    font-size: 11px;
    line-height: 1.45;
    color: #1f2328;
    background: #ffffff;
  }
  .header {
    display: flex;
    justify-content: space-between;
    align-items: flex-end;
    padding-bottom: 8px;
    margin-bottom: 10px;
    border-bottom: 2px solid #0969da;
  }
  .brand-title { font-size: 18px; font-weight: 700; color: #0b192c; margin: 0; }
  .brand-sub { font-size: 10px; color: #59636e; margin-top: 2px; }
  .header-right { text-align: right; font-size: 10px; color: #59636e; }
  .meta-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 8px;
    padding: 8px 10px;
    border: 1px solid #d0d7de;
    border-radius: 6px;
    background: #f6f8fa;
    margin-bottom: 10px;
  }
  .meta-cell label { display: block; font-size: 9.5px; color: #656d76; }
  .meta-cell strong { font-size: 11px; color: #1f2328; }
  .kpi-strip {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 12px;
    border: 1px solid #d0d7de;
    border-radius: 6px;
    margin-bottom: 12px;
    background: #ffffff;
  }
  .kpi-verdict { font-size: 13px; font-weight: 700; }
  .kpi-verdict[data-verdict="FAIL"] { color: #cf222e; }
  .kpi-verdict[data-verdict="RISK"], .kpi-verdict[data-verdict="RESTRICTED_ALERT"] { color: #9a6700; }
  .kpi-verdict[data-verdict="PASS"] { color: #1a7f37; }
  .kpi-nums { display: flex; flex-wrap: wrap; gap: 12px; font-size: 10.5px; color: #424a53; }
  .missing-cas-banner {
    padding: 8px 12px;
    border: 1px solid #f59e0b;
    border-radius: 6px;
    background: #fffbeb;
    color: #92400e;
    font-size: 10.5px;
    margin-bottom: 12px;
  }
  .missing-cas-banner strong { display: block; margin-bottom: 2px; font-size: 11px; }
  .section { margin-bottom: 14px; }
  h2 {
    font-size: 12.5px;
    font-weight: 700;
    color: #0b192c;
    margin: 0 0 6px 0;
    padding-left: 7px;
    border-left: 3px solid #0969da;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    table-layout: fixed;
    font-size: 10px;
  }
  thead { display: table-header-group; }
  tr { break-inside: avoid; page-break-inside: avoid; }
  th, td {
    border: 1px solid #d8dee4;
    padding: 5px 6px;
    vertical-align: middle;
    word-break: break-word;
    text-align: left;
  }
  th { background: #f3f5f8; font-weight: 600; color: #24292f; text-align: center; }
  .col-center { text-align: center; }
  .mono { font-family: "JetBrains Mono", "Consolas", monospace; font-size: 9.5px; }
  .cell-main { font-weight: 600; color: #1f2328; }
  .cell-sub { font-size: 9px; color: #656d76; margin-top: 1px; }
  .cell-group { font-size: 9.5px; font-weight: 600; color: #0550ae; margin-bottom: 1px; }
  .badge {
    display: inline-block;
    padding: 1px 6px;
    border-radius: 4px;
    font-size: 9.5px;
    font-weight: 600;
    white-space: nowrap;
  }
  .badge-fail { background: #ffebe9; color: #cf222e; border: 1px solid #ff8182; }
  .badge-warn { background: #fff8c5; color: #9a6700; border: 1px solid #d4a72c; }
  .badge-pass { background: #dafbe1; color: #1a7f37; border: 1px solid #4ac26b; }
  .badge-muted { background: #f6f8fa; color: #59636e; border: 1px solid #d0d7de; }
  .empty-note { padding: 10px; border: 1px dashed #d0d7de; color: #656d76; text-align: center; }
  .footer-note { margin-top: 8px; font-size: 9px; color: #656d76; text-align: right; }
</style>
</head>
<body>
  <div class="header">
    <div>
      <h1 class="brand-title">ChemShield 化学品合规核查报告</h1>
      <div class="brand-sub">通用级化学品及材料法规筛查系统导出件（口径：${escapeHtml(doc.scope_label)}）</div>
    </div>
    <div class="header-right">
      <div>检测时间：${escapeHtml(doc.meta.evaluatedAt)}</div>
      <div>${doc.meta.sanitized ? "快照模式：脱敏归档记录" : "快照模式：完整数据核查"}</div>
    </div>
  </div>

  <div class="meta-grid">
    <div class="meta-cell"><label>归属项目</label><strong>${escapeHtml(doc.meta.projectName)}${doc.meta.customerName ? `（${escapeHtml(doc.meta.customerName)}）` : ""}</strong></div>
    <div class="meta-cell"><label>配方 / 型号</label><strong>${escapeHtml(doc.meta.modelCode)}</strong></div>
    <div class="meta-cell"><label>核查法规数</label><strong>${doc.summary.regulation_count} 部法规</strong></div>
    <div class="meta-cell"><label>待检物质数</label><strong>${doc.summary.cas_count} 项 CAS</strong></div>
  </div>

  <div class="kpi-strip">
    <div class="kpi-verdict" data-verdict="${escapeHtml(doc.summary.overall_verdict)}">综合判定：${escapeHtml(doc.summary.verdict_label)}</div>
    <div class="kpi-nums">
      <span>超标 ${doc.summary.fail_count}</span>
      <span>缺 CAS ${missingCasCount}</span>
      <span>待核实 ${reviewTotal}</span>
      <span>受限警示 ${warnCount}</span>
      <span>查限值 ${doc.summary.qualitative_count}</span>
      <span>达标 ${doc.summary.pass_count}</span>
      <span>未受控 ${doc.summary.not_listed_count}</span>
    </div>
  </div>

  ${missingCasBannerHtml}

  ${warningsHtml}

  <div class="section">
    <h2>一、物质综合判定汇总（${doc.substances.length} 项）</h2>
    ${
      doc.substances.length === 0
        ? '<div class="empty-note">当前导出筛选范围内无匹配物质条目</div>'
        : `<table>
      <thead>
        <tr>
          <th style="width:5%">序号</th>
          <th style="width:12%">CAS 号</th>
          <th style="width:24%">中文名称</th>
          <th style="width:13%">录入含量</th>
          <th style="width:10%">最严判定</th>
          <th style="width:36%">命中受控法规与摘要</th>
        </tr>
      </thead>
      <tbody>${substanceRowsHtml}</tbody>
    </table>`
    }
  </div>

  <div class="section">
    <h2>二、按法规逐条核查明细（${doc.findings.length} 条）</h2>
    ${
      doc.findings.length === 0
        ? '<div class="empty-note">当前导出筛选范围内无匹配法规核查条目</div>'
        : `<table>
      <thead>
        <tr>
          <th style="width:4%">序号</th>
          <th style="width:20%">法规名称与版本</th>
          <th style="width:10%">CAS 号</th>
          <th style="width:14%">物质名称</th>
          <th style="width:10%">录入含量</th>
          <th style="width:11%">法规限值</th>
          <th style="width:8%">结论</th>
          <th style="width:23%">判定依据与适用说明</th>
        </tr>
      </thead>
      <tbody>${findingRowsHtml}</tbody>
    </table>`
    }
  </div>

  <div class="footer-note">本报告由 ChemShield 自动基于内置结构化法规库与用户录入配方计算生成，具体终端产品认证仍以权威实验室实测为准。</div>
</body>
</html>`;
}

function fallbackBrowserPrintHtml(htmlContent: string): void {
  const iframe = document.createElement("iframe");
  iframe.style.position = "fixed";
  iframe.style.width = "0";
  iframe.style.height = "0";
  iframe.style.border = "0";
  document.body.appendChild(iframe);
  const win = iframe.contentWindow;
  if (!win) {
    document.body.removeChild(iframe);
    throw new Error("无法创建浏览器打印上下文");
  }
  win.document.open();
  win.document.write(htmlContent);
  win.document.close();
  win.focus();
  const cleanup = () => {
    if (iframe.parentNode) {
      iframe.parentNode.removeChild(iframe);
    }
  };
  win.addEventListener("afterprint", cleanup, { once: true });
  setTimeout(() => {
    win.print();
    setTimeout(cleanup, 60_000);
  }, 150);
}

export async function exportReportToPdf(doc: ReportExportDocument): Promise<string | null> {
  const defaultFile = `${formatExportFilenameBase(doc)}.pdf`;
  const html = buildComplianceReportHtml(doc);

  if (isTauri()) {
    const targetPath = await promptSavePath(defaultFile, "PDF 核查报告", ["pdf"]);
    if (!targetPath) return null;
    try {
      return await exportHtmlToPdfFile(html, targetPath);
    } catch (err: unknown) {
      const msg = err instanceof Error ? err.message : String(err);
      if (msg.includes("NO_HEADLESS_BROWSER_AVAILABLE")) {
        fallbackBrowserPrintHtml(html);
        return "PRINT_FALLBACK";
      }
      throw err;
    }
  }

  fallbackBrowserPrintHtml(html);
  return "PRINT_FALLBACK";
}
