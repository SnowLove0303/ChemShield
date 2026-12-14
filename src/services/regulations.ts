import { invoke, isTauri } from "@tauri-apps/api/core";
import { requestWebApi } from "./httpClient";

export interface RegulationProfile {
  authority?: string | null;
  status?: string | null;
  effective_date?: string | null;
  source_ref?: string | null;
  applicable_scenarios?: string | null;
  controlled_objects?: string | null;
  core_requirements?: string | null;
  exemption_rules?: string | null;
  calculation_method?: string | null;
}

export interface RegulationSummary {
  id: string;
  code: string;
  name_zh: string;
  name_en: string | null;
  country_region: string;
  industry: string;
  version: string;
  updated_at: string;
  profile: RegulationProfile | null;
  rule_count: number;
}

export interface RegulationFacets {
  countries: string[];
  industries: string[];
}

export interface RegulationCatalogResponse {
  items: RegulationSummary[];
  facets: RegulationFacets;
}

export interface SubstanceGroupSummary {
  id: string;
  code: string;
  name_zh: string;
  name_en: string | null;
  kind: string;
}

export interface RegulationRuleDetail {
  id: string;
  regulation_id: string;
  group_code: string | null;
  group_name_zh: string | null;
  cas_no: string;
  substance_name: string | null;
  rule_mode: string;
  limit_value: number | null;
  limit_unit: string;
  limit_text?: string | null;
  scope: string | null;
  control_type?: string | null;
  applicable_tags?: string[];
}

export interface RegulationDetailResponse {
  regulation: RegulationSummary;
  groups: SubstanceGroupSummary[];
  rule_modes: string[];
  rules: RegulationRuleDetail[];
}

export interface RegulationFilterQuery {
  country?: string | null;
  industry?: string | null;
  keyword?: string;
}

export interface RegulationDetailQuery {
  regulationId: string;
  groupCode?: string | null;
  ruleMode?: string | null;
  keyword?: string;
}

export async function fetchRegulationCatalog(
  query: RegulationFilterQuery,
): Promise<RegulationCatalogResponse> {
  const normalizedKeyword = query.keyword?.trim() ?? "";
  if (!isTauri()) {
    const params = new URLSearchParams();
    if (query.country) params.set("country", query.country);
    if (query.industry) params.set("industry", query.industry);
    if (normalizedKeyword.length > 0) params.set("keyword", normalizedKeyword);
    const qs = params.toString();
    const res = await requestWebApi<{
      ok: boolean;
      regulations: RegulationSummary[];
      facets?: RegulationFacets;
    }>(`/api/regulations${qs ? `?${qs}` : ""}`);
    return {
      items: res.regulations ?? [],
      facets: res.facets ?? { countries: [], industries: [] },
    };
  }

  return invoke<RegulationCatalogResponse>("list_regulations", {
    country: query.country ?? null,
    industry: query.industry ?? null,
    keyword: normalizedKeyword.length > 0 ? normalizedKeyword : null,
  });
}

export async function fetchRegulationDetail(
  query: RegulationDetailQuery,
): Promise<RegulationDetailResponse> {
  if (!isTauri()) {
    throw new Error("Tauri runtime unavailable");
  }

  const normalizedKeyword = query.keyword?.trim() ?? "";
  return invoke<RegulationDetailResponse>("get_regulation_detail", {
    regulationId: query.regulationId,
    groupCode: query.groupCode ?? null,
    ruleMode: query.ruleMode ?? null,
    keyword: normalizedKeyword.length > 0 ? normalizedKeyword : null,
  });
}
