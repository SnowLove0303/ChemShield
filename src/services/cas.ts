import { invoke, isTauri } from "@tauri-apps/api/core";

export type ConcentrationUnit = "%" | "ppm" | "mg/kg";
export type AssessmentMode = "QUALITATIVE" | "QUANTITATIVE";
export type ValidationSeverity = "EMPTY" | "VALID" | "WARNING" | "ERROR";
export type ConcentrationInputKind =
  | "EXACT"
  | "RANGE"
  | "GREATER_THAN"
  | "GREATER_OR_EQUAL"
  | "LESS_THAN"
  | "LESS_OR_EQUAL";

export interface NormalizedConcentration {
  kind: ConcentrationInputKind;
  lower_ppm: number;
  lower_inclusive: boolean;
  upper_ppm: number | null;
  upper_inclusive: boolean;
}

export interface CasInputRow {
  row_id: string;
  cas_no: string;
  content_raw: string | null;
  unit: ConcentrationUnit;
  material_note: string | null;
}

export interface ValidatedCasRow {
  row_id: string;
  row_number: number;
  normalized_cas: string | null;
  normalized_ppm: number | null;
  concentration_bounds: NormalizedConcentration | null;
  assessment_mode: AssessmentMode | null;
  status: ValidationSeverity;
  is_duplicate: boolean;
  duplicate_rows: number[];
  messages: string[];
}

export interface CasBatchValidation {
  total_rows: number;
  valid_count: number;
  warning_count: number;
  error_count: number;
  duplicate_count: number;
  can_run_check: boolean;
  rows: ValidatedCasRow[];
}

export async function validateCasInputs(
  rows: CasInputRow[],
): Promise<CasBatchValidation> {
  if (!isTauri()) {
    return {
      total_rows: rows.length,
      valid_count: 0,
      warning_count: 0,
      error_count: 0,
      duplicate_count: 0,
      can_run_check: false,
      rows: rows.map((row, idx) => ({
        row_id: row.row_id,
        row_number: idx + 1,
        normalized_cas: null,
        normalized_ppm: null,
        concentration_bounds: null,
        assessment_mode: null,
        status: "EMPTY",
        is_duplicate: false,
        duplicate_rows: [],
        messages: ["待连接桌面引擎校验"],
      })),
    };
  }

  return invoke<CasBatchValidation>("validate_cas_inputs", { rows });
}
