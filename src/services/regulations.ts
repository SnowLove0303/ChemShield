import { invoke, isTauri } from "@tauri-apps/api/core";

export interface RegulationSummary {
  id: string;
  code: string;
  name_zh: string;
  name_en: string | null;
  country_region: string;
  industry: string;
  version: string;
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

export interface RegulationFilterQuery {
  country?: string | null;
  industry?: string | null;
  keyword?: string;
}

export async function fetchRegulationCatalog(
  query: RegulationFilterQuery,
): Promise<RegulationCatalogResponse> {
  if (!isTauri()) {
    return {
      items: [],
      facets: { countries: [], industries: [] },
    };
  }

  const normalizedKeyword = query.keyword?.trim() ?? "";
  return invoke<RegulationCatalogResponse>("list_regulations", {
    country: query.country ?? null,
    industry: query.industry ?? null,
    keyword: normalizedKeyword.length > 0 ? normalizedKeyword : null,
  });
}
