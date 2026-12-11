import type { CheckOutcome, ComplianceCheckItem } from "../services/report";

export const OUTCOME_SEVERITY_RANK: Record<CheckOutcome, number> = {
  FAIL: 7,
  RISK: 6,
  NOT_WHITELISTED: 5,
  REVIEW_REQUIRED: 4,
  MISSING_CAS: 4,
  CONTROLLED_QUALITATIVE: 3,
  RESTRICTED_WARN: 2,
  PASS: 1,
  NOT_APPLICABLE: 0,
  NOT_LISTED: 0,
};

export const OUTCOME_LABEL_MAP: Record<CheckOutcome, string> = {
  FAIL: "超标",
  RISK: "待核实",
  REVIEW_REQUIRED: "限用条件",
  MISSING_CAS: "缺 CAS 待核实",
  NOT_WHITELISTED: "未在白名单",
  CONTROLLED_QUALITATIVE: "受控",
  RESTRICTED_WARN: "受限警示",
  PASS: "达标",
  NOT_APPLICABLE: "场景不适用",
  NOT_LISTED: "未受控",
};

export const RULE_MODE_LABELS: Record<string, string> = {
  BLACKLIST: "禁用 / 限值",
  GROUP_SUM: "同组加和限值",
  WHITELIST: "准用白名单",
  CONDITIONAL: "条件限制",
};

export const CONTROL_TYPE_LABELS: Record<string, string> = {
  EXPOSURE_LABEL: "暴露量警示",
  CUSTOMER_LIST: "企业管控清单",
  SCENARIO_BAN: "特定用途禁用",
  PERMIT_AND_FILING: "许可与备案监管",
  OCCUPATIONAL_CONTROL: "职业防护控制",
  LABEL_AND_USE: "标签与使用规范",
  TRAINING_OR_PROCESS: "使用规范与防护",
  TIERED_LIMIT: "多品类分级",
  BAN: "全面禁用",
};

export const CONTROL_TYPE_LIMIT_DISPLAY: Record<string, string> = {
  EXPOSURE_LABEL: "按暴露量贴标",
  CUSTOMER_LIST: "按客户规格",
  SCENARIO_BAN: "特定用途禁用",
  PERMIT_AND_FILING: "许可与备案监管",
  OCCUPATIONAL_CONTROL: "职业防护控制",
  LABEL_AND_USE: "标签与使用规范",
  TRAINING_OR_PROCESS: "使用规范与防护",
  TIERED_LIMIT: "按品类分级",
  BAN: "全面禁用",
};

export const CONTROL_TYPE_ACTION_PREFIX: Record<string, string> = {
  EXPOSURE_LABEL: "须按暴露量评估/贴警示标签",
  CUSTOMER_LIST: "企业受控清单",
  SCENARIO_BAN: "特定用途禁用（落入下述用途即不符合）",
  PERMIT_AND_FILING: "须落实法定许可、备案及台账管理",
  OCCUPATIONAL_CONTROL: "须落实职业暴露防护与限值管理",
  LABEL_AND_USE: "须落实工业使用包装警示与合规规范",
  TRAINING_OR_PROCESS: "须落实法定使用规范与警示",
  TIERED_LIMIT: "按产品品类对照分级限值",
};

export function isIssueOutcome(outcome: CheckOutcome): boolean {
  return (
    outcome === "FAIL" ||
    outcome === "RISK" ||
    outcome === "REVIEW_REQUIRED" ||
    outcome === "MISSING_CAS" ||
    outcome === "NOT_WHITELISTED" ||
    outcome === "RESTRICTED_WARN"
  );
}

export function isControlledOutcome(outcome: CheckOutcome): boolean {
  return outcome !== "NOT_LISTED" && outcome !== "NOT_APPLICABLE";
}

export function formatRuleMode(mode: string | null | undefined): string {
  if (!mode) return "";
  return RULE_MODE_LABELS[mode] ?? mode;
}

export function formatControlOrMode(
  mode: string | null | undefined,
  controlType?: string | null,
): string {
  if (controlType && CONTROL_TYPE_LABELS[controlType]) {
    return CONTROL_TYPE_LABELS[controlType];
  }
  return formatRuleMode(mode);
}

export function formatDisplayLimit(
  limitDisplay: string,
  controlType?: string | null,
): string {
  if (
    (limitDisplay === "按适用条件" || limitDisplay === "条件限制") &&
    controlType &&
    CONTROL_TYPE_LIMIT_DISPLAY[controlType]
  ) {
    return CONTROL_TYPE_LIMIT_DISPLAY[controlType];
  }
  return limitDisplay;
}

export function formatOutcomeHeadline(item: Pick<
  ComplianceCheckItem,
  "outcome" | "primary_control_type" | "explanation"
>): string {
  if (
    item.outcome === "REVIEW_REQUIRED" &&
    item.primary_control_type &&
    CONTROL_TYPE_ACTION_PREFIX[item.primary_control_type]
  ) {
    return `${CONTROL_TYPE_ACTION_PREFIX[item.primary_control_type]}｜${item.explanation}`;
  }
  return item.explanation;
}

export function shouldShowSeparateScope(item: Pick<
  ComplianceCheckItem,
  "scope_note" | "outcome" | "primary_control_type" | "explanation"
>): boolean {
  if (!item.scope_note || item.outcome === "NOT_APPLICABLE") return false;
  const headline = formatOutcomeHeadline(item);
  return !headline.includes(item.scope_note.slice(0, 18));
}
