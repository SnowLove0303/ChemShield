import { invoke, isTauri } from "@tauri-apps/api/core";

export interface CasNameSearchHit {
  cas_no: string;
  name_zh: string | null;
  name_en: string | null;
  aliases_zh: string | null;
  source: string;
  controlled_reg_count: number;
  controlled_reg_names: string[];
}

export interface BatchCasNameSearchItem {
  query: string;
  hits: CasNameSearchHit[];
}

export async function searchCasByName(
  query: string,
  limit = 25,
): Promise<CasNameSearchHit[]> {
  if (!isTauri() || !query.trim()) return [];
  return invoke<CasNameSearchHit[]>("search_cas_by_name_cmd", {
    query: query.trim(),
    limit,
  });
}

export async function batchSearchCasByNames(
  queries: string[],
  perQueryLimit = 6,
): Promise<BatchCasNameSearchItem[]> {
  if (!isTauri() || queries.length === 0) return [];
  return invoke<BatchCasNameSearchItem[]>("batch_search_cas_by_names_cmd", {
    queries,
    perQueryLimit,
  });
}

export async function lookupCasOnlineByName(query: string): Promise<CasNameSearchHit[]> {
  if (!isTauri() || !query.trim()) return [];
  return invoke<CasNameSearchHit[]>("lookup_cas_online_by_name_cmd", {
    query: query.trim(),
  });
}

export async function cacheCasHitToLocalCatalog(hit: CasNameSearchHit): Promise<void> {
  if (!isTauri()) return;
  await invoke("save_cas_catalog_entry", {
    casNo: hit.cas_no,
    nameZh: hit.name_zh,
    nameEn: hit.name_en,
    aliasesZh: hit.aliases_zh,
    source: hit.source === "PUBCHEM" || hit.source === "WIKIDATA" ? hit.source : "MANUAL",
  });
}
