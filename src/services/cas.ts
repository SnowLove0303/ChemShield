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
  status_label: string;
  assessment_summary: string | null;
  is_duplicate: boolean;
  duplicate_rows: number[];
  messages: string[];
}

export interface CasNameMetadata {
  name_zh: string | null;
  name_en: string | null;
  source: string;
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
        status_label: "待输入",
        assessment_summary: null,
        is_duplicate: false,
        duplicate_rows: [],
        messages: ["待连接桌面引擎校验"],
      })),
    };
  }

  return invoke<CasBatchValidation>("validate_cas_inputs", { rows });
}

export async function resolveCasNames(
  casNumbers: string[],
): Promise<Record<string, CasNameMetadata>> {
  if (!isTauri() || casNumbers.length === 0) {
    return {};
  }
  return invoke<Record<string, CasNameMetadata>>("resolve_cas_names", {
    casNumbers,
  });
}

export async function saveCasCatalogEntry(
  casNo: string,
  nameZh: string | null,
  nameEn: string | null,
  source: string,
): Promise<CasNameMetadata> {
  if (!isTauri()) {
    return { name_zh: nameZh, name_en: nameEn, source };
  }
  return invoke<CasNameMetadata>("save_cas_catalog_entry", {
    casNo,
    nameZh,
    nameEn,
    source,
  });
}

export async function lookupCasOnlineFallback(
  casNo: string,
): Promise<CasNameMetadata> {
  const cleanCas = casNo.trim();
  const sparql = `SELECT ?label WHERE { ?item wdt:P231 "${cleanCas}". ?item rdfs:label ?label. FILTER(LANG(?label) IN ("zh-cn","zh-hans","zh")) } LIMIT 3`;
  const wikidataUrl = `https://query.wikidata.org/sparql?format=json&query=${encodeURIComponent(sparql)}`;
  const pubchemUrl = `https://pubchem.ncbi.nlm.nih.gov/rest/pug/compound/name/${encodeURIComponent(cleanCas)}/property/Title/JSON`;

  const [wdRes, pcRes] = await Promise.allSettled([
    fetch(wikidataUrl, { headers: { Accept: "application/sparql-results+json" } }).then(
      async (resp) => {
        if (!resp.ok) return null;
        const json = (await resp.json()) as {
          results?: { bindings?: Array<{ label?: { value?: string } }> };
        };
        const value = json.results?.bindings?.[0]?.label?.value?.trim() ?? "";
        return value.length > 0 ? value : null;
      },
    ),
    fetch(pubchemUrl).then(async (resp) => {
      if (!resp.ok) return null;
      const json = (await resp.json()) as {
        PropertyTable?: { Properties?: Array<{ Title?: string }> };
      };
      const value = json.PropertyTable?.Properties?.[0]?.Title?.trim() ?? "";
      return value.length > 0 ? value : null;
    }),
  ]);

  const nameZh = wdRes.status === "fulfilled" ? wdRes.value : null;
  const nameEn = pcRes.status === "fulfilled" ? pcRes.value : null;

  if (!nameZh && !nameEn) {
    throw new Error(`在线词库暂未查到 ${cleanCas}，可点击“补充中文名”手工录入`);
  }

  const source = nameZh && nameEn ? "WIKIDATA_PUBCHEM" : nameZh ? "WIKIDATA" : "PUBCHEM";
  return saveCasCatalogEntry(cleanCas, nameZh, nameEn, source);
}
