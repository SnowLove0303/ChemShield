import { useState } from "react";
import {
  lookupCasOnlineFallback,
  saveCasCatalogEntry,
  type CasNameMetadata,
} from "../services/cas";

const NAME_SOURCE_LABELS: Record<string, string> = {
  IECSC: "IECSC 名录",
  REGULATION_LIBRARY: "全库法规",
  MATCHED_RULE: "命中法规",
  WIKIDATA: "Wikidata",
  WIKIDATA_PUBCHEM: "Wikidata",
  PUBCHEM: "PubChem",
  MANUAL: "手工补充",
};

export function formatNameSource(source: string | null | undefined): string | null {
  if (!source) return null;
  return NAME_SOURCE_LABELS[source] ?? source;
}

/**
 * 解析并去重中文常用别名，自动剔除与当前主显示中文名完全一致的词条。
 */
export function parseDistinctAliases(
  nameZh: string | null | undefined,
  aliasesZh: string | null | undefined,
): string[] {
  if (!aliasesZh) return [];
  const primary = (nameZh ?? "").trim();
  const seen = new Set<string>();
  const result: string[] = [];
  for (const raw of aliasesZh.split(/[；;|]+/)) {
    const clean = raw.trim();
    if (!clean || clean === primary || seen.has(clean)) {
      continue;
    }
    seen.add(clean);
    result.push(clean);
  }
  return result;
}

export function buildSubstanceTooltip(
  nameZh: string | null | undefined,
  nameEn: string | null | undefined,
  aliasesZh: string | null | undefined,
  source: string | null | undefined,
): string {
  const aliases = parseDistinctAliases(nameZh, aliasesZh);
  const sourceLabel = formatNameSource(source);
  return [
    nameZh?.trim() || null,
    aliases.length > 0 ? `常用名：${aliases.join(" / ")}` : null,
    nameEn?.trim() || null,
    sourceLabel ? `来源：${sourceLabel}` : null,
  ]
    .filter(Boolean)
    .join("，");
}

export interface SubstanceNameCellProps {
  casNo: string;
  nameZh: string | null;
  nameEn: string | null;
  aliasesZh?: string | null;
  source: string | null;
  allowOnlineLookup?: boolean;
  readOnlyCatalog?: boolean;
  emptyText?: string;
  compactMaxAliases?: number;
  onCatalogUpdated: (casNo: string, meta: CasNameMetadata) => void;
}

export function SubstanceNameCell({
  casNo,
  nameZh,
  nameEn,
  aliasesZh,
  source,
  allowOnlineLookup = false,
  readOnlyCatalog = false,
  emptyText = "暂未收录",
  compactMaxAliases = 2,
  onCatalogUpdated,
}: SubstanceNameCellProps) {
  const [isEditing, setIsEditing] = useState(false);
  const [draft, setDraft] = useState("");
  const [saving, setSaving] = useState(false);
  const [lookingUp, setLookingUp] = useState(false);
  const [errText, setErrText] = useState<string | null>(null);

  const allAliases = parseDistinctAliases(nameZh, aliasesZh);
  const previewAliases = allAliases.slice(0, compactMaxAliases);
  const tooltip = buildSubstanceTooltip(nameZh, nameEn, aliasesZh, source);

  const startEdit = () => {
    setDraft(nameZh ?? "");
    setErrText(null);
    setIsEditing(true);
  };

  const handleSave = async () => {
    const clean = draft.trim();
    if (!clean || saving) return;
    setSaving(true);
    setErrText(null);
    try {
      const meta = await saveCasCatalogEntry(casNo, clean, nameEn, aliasesZh ?? null, "MANUAL");
      onCatalogUpdated(casNo, meta);
      setIsEditing(false);
    } catch (err) {
      setErrText(err instanceof Error ? err.message : String(err ?? "保存失败"));
    } finally {
      setSaving(false);
    }
  };

  const handleOnlineLookup = async () => {
    setErrText(null);
    setLookingUp(true);
    try {
      const meta = await lookupCasOnlineFallback(casNo);
      onCatalogUpdated(casNo, meta);
    } catch (err) {
      setErrText(err instanceof Error ? err.message : String(err ?? "联网查询失败"));
    } finally {
      setLookingUp(false);
    }
  };

  if (isEditing) {
    return (
      <div className="rpt-inline-edit">
        <input
          type="text"
          className="cas-cell-input rpt-inline-input"
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              void handleSave();
            } else if (e.key === "Escape") {
              setIsEditing(false);
            }
          }}
          placeholder="输入中文名或常用名"
          aria-label={`编辑 ${casNo} 中文名称`}
          autoFocus
        />
        <div className="rpt-inline-actions">
          <button
            type="button"
            className="rpt-inline-link"
            disabled={saving || !draft.trim()}
            onClick={() => void handleSave()}
          >
            {saving ? "保存中…" : "保存"}
          </button>
          <button
            type="button"
            className="rpt-inline-link rpt-inline-muted"
            onClick={() => setIsEditing(false)}
          >
            取消
          </button>
        </div>
        {errText && <div className="rpt-inline-err">{errText}</div>}
      </div>
    );
  }

  if (nameZh) {
    return (
      <div className="zhname-cell" title={tooltip || undefined}>
        <div className="rpt-zhname-row">
          <span className="zhname-primary">{nameZh}</span>
          {!readOnlyCatalog && (
            <button
              type="button"
              className="rpt-inline-link rpt-hover-edit"
              onClick={startEdit}
            >
              改名
            </button>
          )}
        </div>
        {previewAliases.length > 0 && (
          <div
            className="zhname-aliases"
            title={`常用名：${allAliases.join(" / ")}`}
          >
            常用名：{previewAliases.join(" / ")}
            {allAliases.length > previewAliases.length ? " 等" : ""}
          </div>
        )}
      </div>
    );
  }

  return (
    <div className="rpt-zhname-cell">
      <div className="rpt-zhname-row">
        <span className="rpt-muted">{emptyText}</span>
        {!readOnlyCatalog && !allowOnlineLookup && (
          <button
            type="button"
            className="rpt-inline-link rpt-hover-edit"
            onClick={startEdit}
          >
            补充中文名
          </button>
        )}
      </div>
      {!readOnlyCatalog && allowOnlineLookup && (
        <div className="rpt-inline-actions">
          <button
            type="button"
            className="rpt-inline-link"
            disabled={lookingUp}
            onClick={() => void handleOnlineLookup()}
          >
            {lookingUp ? "查询中…" : "联网查名称"}
          </button>
          <button
            type="button"
            className="rpt-inline-link"
            onClick={startEdit}
          >
            补充中文名
          </button>
        </div>
      )}
      {errText && <div className="rpt-inline-err">{errText}</div>}
    </div>
  );
}
