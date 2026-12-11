import { isTauri } from "@tauri-apps/api/core";
import * as XLSX from "xlsx";
import { uint8ArrayToBase64 } from "../services/enterpriseDocs";
import { promptSavePath, writeBinaryExportFile } from "../services/fileBridge";
import {
  formatExportFilenameBase,
  type ReportExportDocument,
} from "./reportExportModel";

function buildOverviewSheet(doc: ReportExportDocument): XLSX.WorkSheet {
  const warnCount = doc.summary.warn_count ?? 0;
  const missingCasCount = doc.summary.missing_cas_count ?? 0;
  const reviewTotal =
    doc.summary.risk_count + doc.summary.review_count + doc.summary.not_whitelisted_count;

  const rows: Array<Array<string | number>> = [
    ["ChemShield 化学品合规核查总览报告"],
    [],
    ["项目名称", doc.meta.projectName, "客户名称", doc.meta.customerName ?? "—"],
    ["配方 / 型号", doc.meta.modelCode, "检测时间", doc.meta.evaluatedAt],
    [
      "导出范围",
      doc.scope_label,
      "快照类型",
      doc.meta.sanitized ? "脱敏历史快照（不含配方含量）" : "完整核查明细",
    ],
    ["综合判定结论", doc.summary.verdict_label, "核查规模", `${doc.summary.regulation_count} 部法规 / ${doc.summary.cas_count} 项 CAS`],
    [],
    ["核查统计指标", "数量", "说明"],
    ["超标项（FAIL）", doc.summary.fail_count, "超出法规限值或命中禁止条款"],
    ["缺 CAS 待核实（MISSING_CAS）", missingCasCount, "商业机密或未披露 CAS 成分，缺乏 CAS 号无法自动比对法规清单"],
    ["待核实与限用条件（RISK / REVIEW）", reviewTotal, "区间跨限值或需对照场景/暴露量复核"],
    ["受限警示（RESTRICTED_WARN）", warnCount, "命中受限清单但当前浓度未超限，须关注杂质控制"],
    ["查限值（QUALITATIVE）", doc.summary.qualitative_count, "未填含量，按定性清单给出限值要求"],
    ["达标（PASS）", doc.summary.pass_count, "白名单命中或明确达标条款"],
    ["场景不适用（NOT_APPLICABLE）", doc.summary.not_applicable_count ?? 0, "按已选产品场景画像自动排除"],
    ["未受控（NOT_LISTED）", doc.summary.not_listed_count, "所选法规清单未列管"],
    ["同组 / 重复累计警示", doc.summary.group_warning_count, "同组物质加和或同 CAS 多行合并风险"],
  ];

  const ws = XLSX.utils.aoa_to_sheet(rows);
  ws["!cols"] = [{ wch: 28 }, { wch: 28 }, { wch: 16 }, { wch: 44 }];
  return ws;
}

function buildSubstanceSheet(doc: ReportExportDocument): XLSX.WorkSheet {
  const header = [
    "序号",
    "CAS 号",
    "中文名称",
    "常用名 / 别名",
    "录入含量",
    "折算 ppm",
    "最严判定",
    "受控法规数",
    "判定汇总说明",
  ];
  const body = doc.substances.map((row) => [
    row.row_number,
    row.cas_no,
    row.substance_name_zh,
    row.aliases_zh ?? "—",
    row.input_display,
    row.converted_ppm_display ?? "—",
    row.worst_outcome_label,
    row.controlled_reg_names.length,
    row.summary_note,
  ]);
  const ws = XLSX.utils.aoa_to_sheet([header, ...body]);
  ws["!cols"] = [
    { wch: 8 },
    { wch: 15 },
    { wch: 28 },
    { wch: 24 },
    { wch: 16 },
    { wch: 16 },
    { wch: 12 },
    { wch: 12 },
    { wch: 52 },
  ];
  return ws;
}

function buildFindingsSheet(doc: ReportExportDocument): XLSX.WorkSheet {
  const header = [
    "序号",
    "法规名称",
    "法规编码",
    "国家 / 地区",
    "适用行业",
    "法规版本",
    "CAS 号",
    "物质名称",
    "录入含量",
    "折算 ppm",
    "管控组 / 条款",
    "规则类型",
    "法规限值",
    "核查结论",
    "详细判定依据",
  ];
  const body = doc.findings.map((f, idx) => [
    idx + 1,
    f.regulation_name_zh,
    f.regulation_code,
    f.country_region,
    f.industry,
    f.version,
    f.cas_no,
    f.substance_name_zh,
    f.input_display,
    f.converted_ppm_display ?? "—",
    f.primary_group_name,
    f.rule_mode_label,
    f.limit_display,
    f.outcome_label,
    f.explanation,
  ]);
  const ws = XLSX.utils.aoa_to_sheet([header, ...body]);
  ws["!cols"] = [
    { wch: 7 },
    { wch: 30 },
    { wch: 22 },
    { wch: 14 },
    { wch: 20 },
    { wch: 24 },
    { wch: 14 },
    { wch: 26 },
    { wch: 14 },
    { wch: 14 },
    { wch: 26 },
    { wch: 14 },
    { wch: 22 },
    { wch: 12 },
    { wch: 54 },
  ];
  return ws;
}

function buildGroupWarningsSheet(doc: ReportExportDocument): XLSX.WorkSheet {
  const header = [
    "序号",
    "法规名称",
    "合并分组 / 警示项",
    "涉及 CAS 列表",
    "合并含量",
    "组限值",
    "合并结论",
    "说明",
  ];
  const body =
    doc.group_warnings.length > 0
      ? doc.group_warnings.map((w, idx) => [
          idx + 1,
          w.regulation_name_zh,
          w.label,
          w.cas_list.join("、"),
          w.combined_ppm_display,
          w.limit_display,
          w.outcome_label,
          w.message,
        ])
      : [["—", "无同组或重复累计超限警示", "", "", "", "", "", ""]];

  const ws = XLSX.utils.aoa_to_sheet([header, ...body]);
  ws["!cols"] = [
    { wch: 7 },
    { wch: 30 },
    { wch: 26 },
    { wch: 28 },
    { wch: 16 },
    { wch: 16 },
    { wch: 12 },
    { wch: 52 },
  ];
  return ws;
}

export function buildReportWorkbookBytes(doc: ReportExportDocument): Uint8Array {
  const wb = XLSX.utils.book_new();
  XLSX.utils.book_append_sheet(wb, buildOverviewSheet(doc), "核查总览");
  XLSX.utils.book_append_sheet(wb, buildSubstanceSheet(doc), "按物质综合");
  XLSX.utils.book_append_sheet(wb, buildFindingsSheet(doc), "按法规明细");
  XLSX.utils.book_append_sheet(wb, buildGroupWarningsSheet(doc), "同组累计警示");
  const raw = XLSX.write(wb, { type: "array", bookType: "xlsx" }) as ArrayBuffer | Uint8Array;
  return raw instanceof Uint8Array ? raw : new Uint8Array(raw);
}

export async function exportReportToExcel(doc: ReportExportDocument): Promise<string | null> {
  const defaultFile = `${formatExportFilenameBase(doc)}.xlsx`;
  const bytes = buildReportWorkbookBytes(doc);

  if (isTauri()) {
    const targetPath = await promptSavePath(defaultFile, "Excel 工作簿", ["xlsx"]);
    if (!targetPath) return null;
    const base64 = uint8ArrayToBase64(bytes);
    return writeBinaryExportFile(targetPath, base64);
  }

  const blob = new Blob([new Uint8Array(bytes)], {
    type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
  });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = defaultFile;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
  return defaultFile;
}
