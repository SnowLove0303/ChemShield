import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Edit3,
  ExternalLink,
  FileText,
  Paperclip,
  Plus,
  Save,
  Search,
  Trash2,
  Upload,
  X,
} from "lucide-react";
import {
  deleteEnterpriseDoc,
  fileToBase64,
  getEnterpriseDoc,
  importEnterpriseDocFile,
  listEnterpriseDocs,
  openEnterpriseDocAttachment,
  PRESET_ENTERPRISE_CATEGORIES,
  saveEnterpriseDoc,
  type EnterpriseDocRecord,
  type EnterpriseDocSummary,
} from "../services/enterpriseDocs";
import { EnterpriseDocOfficeViewer } from "./EnterpriseDocOfficeViewer";

export interface EnterpriseDocsViewProps {
  workspaceLabel?: string;
}

interface EditorDraft {
  id: string | null;
  title: string;
  category: string;
  customer_or_market: string;
  version: string;
  effective_date: string;
  summary: string;
  content_markdown: string;
}

function emptyDraft(defaultCategory = "冲突矿产"): EditorDraft {
  return {
    id: null,
    title: "",
    category: defaultCategory,
    customer_or_market: "",
    version: "",
    effective_date: "",
    summary: "",
    content_markdown: "",
  };
}

function draftFromRecord(doc: EnterpriseDocRecord): EditorDraft {
  return {
    id: doc.id,
    title: doc.title,
    category: doc.category,
    customer_or_market: doc.customer_or_market ?? "",
    version: doc.version ?? "",
    effective_date: doc.effective_date ?? "",
    summary: doc.summary ?? "",
    content_markdown: doc.content_markdown,
  };
}

function formatFileSize(bytes: number | null): string {
  if (!bytes || bytes <= 0) return "";
  if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  return `${Math.max(1, Math.round(bytes / 1024))} KB`;
}

function inferCategoryFromFilename(fileName: string): string {
  const lower = fileName.toLowerCase();
  if (lower.includes("冲突") || lower.includes("3tg") || lower.includes("cmrt")) {
    return "冲突矿产";
  }
  if (
    lower.includes("保证书") ||
    lower.includes("声明") ||
    lower.includes("declaration") ||
    lower.includes("承诺")
  ) {
    return "保证书与声明";
  }
  if (lower.includes("报告") || lower.includes("report") || lower.includes("鉴定") || lower.includes("证书")) {
    return "检测与认证报告";
  }
  if (
    lower.includes("标准") ||
    lower.includes("规范") ||
    lower.includes("spec") ||
    lower.includes("登记表") ||
    lower.includes("调查表") ||
    lower.includes("rmir") ||
    lower.includes("traq")
  ) {
    return "客户规范与标准";
  }
  return "其他合规文件";
}

export function EnterpriseDocsView({ workspaceLabel }: EnterpriseDocsViewProps) {
  const [items, setItems] = useState<EnterpriseDocSummary[]>([]);
  const [categories, setCategories] = useState<string[]>([]);
  const [totalCount, setTotalCount] = useState<number>(0);
  const [selectedCategory, setSelectedCategory] = useState<string>("");
  const [keyword, setKeyword] = useState<string>("");
  const [activeId, setActiveId] = useState<string | null>(null);
  const [activeDoc, setActiveDoc] = useState<EnterpriseDocRecord | null>(null);
  const [isEditing, setIsEditing] = useState<boolean>(false);
  const [draft, setDraft] = useState<EditorDraft>(() => emptyDraft());
  const [loadingList, setLoadingList] = useState<boolean>(true);
  const [loadingDetail, setLoadingDetail] = useState<boolean>(false);
  const [submitting, setSubmitting] = useState<boolean>(false);
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  const fileInputRef = useRef<HTMLInputElement | null>(null);

  const refreshList = useCallback(
    async (preferSelectId?: string | null) => {
      setLoadingList(true);
      setErrorMessage(null);
      try {
        const res = await listEnterpriseDocs(selectedCategory || null, keyword);
        setItems(res.items);
        setCategories(res.categories);
        setTotalCount(res.total_count);
        if (preferSelectId !== undefined) {
          setActiveId(preferSelectId);
        } else {
          setActiveId((prev) => {
            if (prev && res.items.some((it) => it.id === prev)) return prev;
            return res.items[0]?.id ?? null;
          });
        }
      } catch (err: unknown) {
        setErrorMessage(err instanceof Error ? err.message : String(err));
      } finally {
        setLoadingList(false);
      }
    },
    [selectedCategory, keyword],
  );

  useEffect(() => {
    void refreshList();
  }, [refreshList]);

  useEffect(() => {
    if (!activeId) {
      setActiveDoc(null);
      return;
    }
    let cancelled = false;
    setLoadingDetail(true);
    getEnterpriseDoc(activeId)
      .then((doc) => {
        if (!cancelled) {
          setActiveDoc(doc);
          setConfirmDeleteId(null);
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setErrorMessage(err instanceof Error ? err.message : String(err));
        }
      })
      .finally(() => {
        if (!cancelled) {
          setLoadingDetail(false);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [activeId]);

  const allCategoryOptions = useMemo(() => {
    const merged = new Set<string>(PRESET_ENTERPRISE_CATEGORIES);
    for (const c of categories) {
      if (c.trim()) merged.add(c.trim());
    }
    return Array.from(merged);
  }, [categories]);

  const handleStartCreate = () => {
    setErrorMessage(null);
    setStatusMessage(null);
    setConfirmDeleteId(null);
    setDraft(emptyDraft(selectedCategory || "冲突矿产"));
    setIsEditing(true);
  };

  const handleStartEdit = () => {
    if (!activeDoc) return;
    setErrorMessage(null);
    setStatusMessage(null);
    setDraft(draftFromRecord(activeDoc));
    setIsEditing(true);
  };

  const handleSave = async (event: React.FormEvent) => {
    event.preventDefault();
    if (!draft.title.trim() || submitting) return;
    setSubmitting(true);
    setErrorMessage(null);
    setStatusMessage(null);
    try {
      const saved = await saveEnterpriseDoc({
        id: draft.id,
        title: draft.title.trim(),
        category: draft.category.trim() || "其他合规文件",
        customer_or_market: draft.customer_or_market.trim() || null,
        version: draft.version.trim() || null,
        effective_date: draft.effective_date.trim() || null,
        summary: draft.summary.trim() || null,
        content_markdown: draft.content_markdown,
      });
      setActiveDoc(saved);
      setIsEditing(false);
      setStatusMessage(draft.id ? "已保存文档修订" : "已新建企业法规文档");
      await refreshList(saved.id);
    } catch (err: unknown) {
      setErrorMessage(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const handleImportFiles = async (fileList: FileList | null) => {
    if (!fileList || fileList.length === 0 || submitting) return;
    setSubmitting(true);
    setErrorMessage(null);
    setStatusMessage(null);
    let importedCount = 0;
    let lastDoc: EnterpriseDocRecord | null = null;
    const failedNames: string[] = [];

    try {
      for (const file of Array.from(fileList)) {
        try {
          const base64 = await fileToBase64(file);
          const category = selectedCategory || inferCategoryFromFilename(file.name);
          const created = await importEnterpriseDocFile({
            file_name: file.name,
            content_base64: base64,
            category,
          });
          importedCount += 1;
          lastDoc = created;
        } catch {
          failedNames.push(file.name);
        }
      }
      if (lastDoc) {
        setActiveDoc(lastDoc);
        setIsEditing(false);
        await refreshList(lastDoc.id);
      }
      if (importedCount > 0 && failedNames.length === 0) {
        setStatusMessage(`已成功导入 ${importedCount} 份本地法规文档至当前工作区`);
      } else if (importedCount > 0 && failedNames.length > 0) {
        setStatusMessage(`已导入 ${importedCount} 份，${failedNames.length} 份失败（${failedNames.join("、")}）`);
      } else if (failedNames.length > 0) {
        setErrorMessage(`导入失败：${failedNames.join("、")}`);
      }
    } finally {
      setSubmitting(false);
      if (fileInputRef.current) {
        fileInputRef.current.value = "";
      }
    }
  };

  const handleDelete = async (docId: string) => {
    if (submitting) return;
    setSubmitting(true);
    setErrorMessage(null);
    setStatusMessage(null);
    try {
      await deleteEnterpriseDoc(docId);
      setConfirmDeleteId(null);
      setIsEditing(false);
      setActiveDoc(null);
      setStatusMessage("已删除该企业法规文档及附件");
      await refreshList(null);
    } catch (err: unknown) {
      setErrorMessage(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const handleOpenAttachment = async (docId: string) => {
    setErrorMessage(null);
    try {
      await openEnterpriseDocAttachment(docId);
    } catch (err: unknown) {
      setErrorMessage(err instanceof Error ? err.message : String(err));
    }
  };

  return (
    <div className="edoc-shell">
      <div className="edoc-toolbar">
        <div className="edoc-toolbar-filters">
          <label className="reg-search-box edoc-search">
            <Search size={14} className="reg-search-icon" strokeWidth={1.75} aria-hidden="true" />
            <input
              type="search"
              className="reg-search-input"
              value={keyword}
              onChange={(e) => setKeyword(e.target.value)}
              placeholder="搜索标题、客户或正文"
              aria-label="搜索企业法规文档"
            />
            {keyword && (
              <button
                type="button"
                className="reg-search-clear"
                aria-label="清空搜索"
                onClick={() => setKeyword("")}
              >
                <X size={13} strokeWidth={1.75} aria-hidden="true" />
              </button>
            )}
          </label>

          <div className="edoc-cat-strip" role="group" aria-label="文档分类筛选">
            <button
              type="button"
              className="edoc-cat-chip"
              data-active={selectedCategory === "" ? "true" : "false"}
              onClick={() => setSelectedCategory("")}
            >
              全部
            </button>
            {allCategoryOptions.map((cat) => (
              <button
                key={cat}
                type="button"
                className="edoc-cat-chip"
                data-active={selectedCategory === cat ? "true" : "false"}
                onClick={() => setSelectedCategory((prev) => (prev === cat ? "" : cat))}
              >
                {cat}
              </button>
            ))}
          </div>
        </div>

        <div className="edoc-toolbar-actions">
          <span className="edoc-count-label" title={workspaceLabel ? `工作区：${workspaceLabel}` : undefined}>
            {totalCount} 份
          </span>
          <input
            ref={fileInputRef}
            type="file"
            multiple
            className="edoc-hidden-input"
            accept=".doc,.docx,.pdf,.xls,.xlsx,.md,.txt,.csv,.zip"
            onChange={(e) => void handleImportFiles(e.target.files)}
          />
          <button
            type="button"
            className="cas-secondary-btn"
            disabled={submitting}
            onClick={() => fileInputRef.current?.click()}
          >
            <Upload size={14} strokeWidth={1.75} aria-hidden="true" />
            <span>导入文件</span>
          </button>
          <button
            type="button"
            className="cas-primary-btn"
            disabled={submitting}
            onClick={handleStartCreate}
          >
            <Plus size={14} strokeWidth={1.75} aria-hidden="true" />
            <span>新建文档</span>
          </button>
        </div>
      </div>

      {statusMessage && (
        <div className="edoc-banner edoc-banner-ok" role="status">
          <span>{statusMessage}</span>
          <button
            type="button"
            className="edoc-banner-close"
            aria-label="关闭提示"
            onClick={() => setStatusMessage(null)}
          >
            <X size={13} strokeWidth={1.75} aria-hidden="true" />
          </button>
        </div>
      )}

      {errorMessage && (
        <div className="edoc-banner edoc-banner-err" role="alert">
          <span>{errorMessage}</span>
          <button
            type="button"
            className="edoc-banner-close"
            aria-label="关闭错误提示"
            onClick={() => setErrorMessage(null)}
          >
            <X size={13} strokeWidth={1.75} aria-hidden="true" />
          </button>
        </div>
      )}

      <div className="edoc-split">
        <aside className="edoc-sidebar" aria-label="企业法规文档列表">
          <div className="edoc-list">
            {loadingList ? (
              <div className="edoc-empty-list">加载中…</div>
            ) : items.length === 0 ? (
              <div className="edoc-empty-list">
                {totalCount === 0 ? "暂无文档" : "无匹配结果"}
              </div>
            ) : (
              items.map((item) => {
                const selected = !isEditing && activeId === item.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    className="edoc-list-item"
                    data-active={selected ? "true" : "false"}
                    onClick={() => {
                      setIsEditing(false);
                      setActiveId(item.id);
                    }}
                  >
                    <div className="edoc-item-top">
                      <span className="edoc-item-title">{item.title}</span>
                      <span className="edoc-item-cat">{item.category}</span>
                    </div>
                    <div className="edoc-item-meta">
                      {item.customer_or_market && <span>{item.customer_or_market}</span>}
                      {item.attachment_name && (
                        <span className="edoc-item-att">
                          <Paperclip size={11} strokeWidth={1.75} aria-hidden="true" />
                          原件
                        </span>
                      )}
                      <span>{item.updated_at.slice(0, 10)}</span>
                    </div>
                  </button>
                );
              })
            )}
          </div>
        </aside>

        <section className="edoc-main" aria-label="文档详情与编辑">
          {isEditing ? (
            <form className="edoc-editor" onSubmit={(e) => void handleSave(e)}>
              <div className="edoc-editor-head">
                <h3>{draft.id ? "编辑企业法规文档" : "新建企业法规文档"}</h3>
                <div className="edoc-editor-actions">
                  <button
                    type="button"
                    className="cas-secondary-btn"
                    disabled={submitting}
                    onClick={() => setIsEditing(false)}
                  >
                    取消
                  </button>
                  <button
                    type="submit"
                    className="cas-primary-btn"
                    disabled={submitting || !draft.title.trim()}
                  >
                    <Save size={14} strokeWidth={1.75} aria-hidden="true" />
                    <span>{submitting ? "保存中…" : "保存"}</span>
                  </button>
                </div>
              </div>

              <div className="edoc-form-grid">
                <label className="edoc-field edoc-field-wide">
                  <span>文档标题 *</span>
                  <input
                    type="text"
                    className="prj-input"
                    required
                    value={draft.title}
                    onChange={(e) => setDraft((prev) => ({ ...prev, title: e.target.value }))}
                    placeholder="例如：无冲突矿产保证书（2026版）"
                  />
                </label>

                <label className="edoc-field">
                  <span>文档分类</span>
                  <input
                    type="text"
                    className="prj-input"
                    list="edoc-category-datalist"
                    value={draft.category}
                    onChange={(e) => setDraft((prev) => ({ ...prev, category: e.target.value }))}
                    placeholder="选择或输入自定义分类"
                  />
                  <datalist id="edoc-category-datalist">
                    {allCategoryOptions.map((cat) => (
                      <option key={cat} value={cat} />
                    ))}
                  </datalist>
                </label>

                <label className="edoc-field">
                  <span>适用客户 / 市场</span>
                  <input
                    type="text"
                    className="prj-input"
                    value={draft.customer_or_market}
                    onChange={(e) =>
                      setDraft((prev) => ({ ...prev, customer_or_market: e.target.value }))
                    }
                    placeholder="例如：全球电子供应链、立邦、宜家"
                  />
                </label>

                <label className="edoc-field">
                  <span>版本号</span>
                  <input
                    type="text"
                    className="prj-input"
                    value={draft.version}
                    onChange={(e) => setDraft((prev) => ({ ...prev, version: e.target.value }))}
                    placeholder="例如：第八版 / 2026"
                  />
                </label>

                <label className="edoc-field">
                  <span>生效 / 签署日期</span>
                  <input
                    type="text"
                    className="prj-input"
                    value={draft.effective_date}
                    onChange={(e) =>
                      setDraft((prev) => ({ ...prev, effective_date: e.target.value }))
                    }
                    placeholder="例如：2026-08-18"
                  />
                </label>

                <label className="edoc-field edoc-field-wide">
                  <span>核心摘要 / 备注</span>
                  <input
                    type="text"
                    className="prj-input"
                    value={draft.summary}
                    onChange={(e) => setDraft((prev) => ({ ...prev, summary: e.target.value }))}
                    placeholder="一句话说明适用范围或核心承诺要点"
                  />
                </label>

                <label className="edoc-field edoc-field-wide edoc-field-body">
                  <span>法规条款 / 声明正文（支持全文检索与编辑）</span>
                  <textarea
                    className="edoc-textarea"
                    rows={14}
                    value={draft.content_markdown}
                    onChange={(e) =>
                      setDraft((prev) => ({ ...prev, content_markdown: e.target.value }))
                    }
                    placeholder="在此编写或粘贴声明条款、客户要求细则、豁免说明等文本内容…"
                  />
                </label>
              </div>
            </form>
          ) : loadingDetail ? (
            <div className="edoc-empty-main">正在读取文档内容…</div>
          ) : !activeDoc ? (
            <div className="edoc-empty-main">
              <FileText size={24} strokeWidth={1.5} aria-hidden="true" />
              <span>暂无选中文档</span>
              <div className="edoc-empty-actions">
                <button
                  type="button"
                  className="cas-secondary-btn"
                  disabled={submitting}
                  onClick={() => fileInputRef.current?.click()}
                >
                  <Upload size={13} strokeWidth={1.75} aria-hidden="true" />
                  <span>导入文件</span>
                </button>
                <button
                  type="button"
                  className="cas-primary-btn"
                  disabled={submitting}
                  onClick={handleStartCreate}
                >
                  <Plus size={13} strokeWidth={1.75} aria-hidden="true" />
                  <span>新建文档</span>
                </button>
              </div>
            </div>
          ) : (
            <div className="edoc-reader">
              <div className="edoc-reader-head">
                <div className="edoc-reader-title-wrap">
                  <div className="edoc-reader-badges">
                    <span className="edoc-item-cat">{activeDoc.category}</span>
                    {activeDoc.version && <span className="edoc-meta-pill">版本：{activeDoc.version}</span>}
                    {activeDoc.effective_date && (
                      <span className="edoc-meta-pill">日期：{activeDoc.effective_date}</span>
                    )}
                    {activeDoc.customer_or_market && (
                      <span className="edoc-meta-pill">适用：{activeDoc.customer_or_market}</span>
                    )}
                  </div>
                  <h3 className="edoc-reader-title">{activeDoc.title}</h3>
                  {activeDoc.summary && <p className="edoc-reader-summary">{activeDoc.summary}</p>}
                </div>

                <div className="edoc-reader-actions">
                  <button
                    type="button"
                    className="cas-secondary-btn"
                    onClick={handleStartEdit}
                  >
                    <Edit3 size={13} strokeWidth={1.75} aria-hidden="true" />
                    <span>{activeDoc.attachment_name ? "编辑信息" : "编辑"}</span>
                  </button>
                  {confirmDeleteId === activeDoc.id ? (
                    <>
                      <button
                        type="button"
                        className="prj-danger-btn"
                        disabled={submitting}
                        onClick={() => void handleDelete(activeDoc.id)}
                      >
                        确认删除
                      </button>
                      <button
                        type="button"
                        className="cas-mini-btn"
                        onClick={() => setConfirmDeleteId(null)}
                      >
                        取消
                      </button>
                    </>
                  ) : (
                    <button
                      type="button"
                      className="prj-icon-btn"
                      aria-label="删除文档"
                      onClick={() => setConfirmDeleteId(activeDoc.id)}
                    >
                      <Trash2 size={14} strokeWidth={1.75} aria-hidden="true" />
                    </button>
                  )}
                </div>
              </div>

              {activeDoc.attachment_name && (
                <div className="edoc-attachment-bar">
                  <div className="edoc-att-info">
                    <Paperclip size={14} strokeWidth={1.75} aria-hidden="true" />
                    <span className="edoc-att-name">{activeDoc.attachment_name}</span>
                    {activeDoc.attachment_size_bytes && (
                      <span className="edoc-att-size">
                        （{formatFileSize(activeDoc.attachment_size_bytes)}）
                      </span>
                    )}
                  </div>
                  <button
                    type="button"
                    className="cas-secondary-btn"
                    onClick={() => void handleOpenAttachment(activeDoc.id)}
                  >
                    <ExternalLink size={13} strokeWidth={1.75} aria-hidden="true" />
                    <span>打开原件</span>
                  </button>
                </div>
              )}

              <div className="edoc-reader-body">
                {activeDoc.attachment_name ? (
                  <EnterpriseDocOfficeViewer
                    doc={activeDoc}
                    onOpenExternal={() => void handleOpenAttachment(activeDoc.id)}
                    onAttachmentSaved={(updated) => {
                      setActiveDoc(updated);
                      void refreshList(updated.id);
                    }}
                  />
                ) : activeDoc.content_markdown.trim() ? (
                  <pre className="edoc-content-pre edoc-text-scroll">
                    {activeDoc.content_markdown}
                  </pre>
                ) : (
                  <div className="edoc-no-body">暂无正文，可点击上方「编辑」录入内容。</div>
                )}
              </div>

              <div className="edoc-reader-foot">
                <span>最后更新：{activeDoc.updated_at}</span>
              </div>
            </div>
          )}
        </section>
      </div>
    </div>
  );
}
