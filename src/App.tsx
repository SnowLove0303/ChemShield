import { useState } from "react";
import { BrandWordmark } from "./components/BrandWordmark";
import { CasCheckView } from "./components/CasCheckView";
import { RegulationLibraryView } from "./components/RegulationLibraryView";
import { SidebarNav } from "./components/SidebarNav";
import { SubNavBar } from "./components/SubNavBar";
import { APP_BRAND_NAME, PRIMARY_NAV_ITEMS } from "./config/navigation";

export function App() {
  const [activePrimaryId, setActivePrimaryId] = useState<string>(PRIMARY_NAV_ITEMS[0].id);
  const [activeSubByPrimary, setActiveSubByPrimary] = useState<Record<string, string>>(() => {
    const initial: Record<string, string> = {};
    for (const item of PRIMARY_NAV_ITEMS) {
      if (item.subItems && item.subItems.length > 0) {
        initial[item.id] = item.subItems[0].id;
      }
    }
    return initial;
  });
  const [collapsed, setCollapsed] = useState<boolean>(false);

  const activePrimary = PRIMARY_NAV_ITEMS.find((item) => item.id === activePrimaryId);
  const subItems = activePrimary?.subItems ?? [];
  const activeSubId = activeSubByPrimary[activePrimaryId] ?? subItems[0]?.id ?? "";
  const activeSub = subItems.find((sub) => sub.id === activeSubId);

  const handleSelectSub = (subId: string) => {
    setActiveSubByPrimary((prev) => ({
      ...prev,
      [activePrimaryId]: subId,
    }));
  };

  return (
    <div className="app-shell">
      <SidebarNav
        brandName={APP_BRAND_NAME}
        brandSlot={<BrandWordmark label={APP_BRAND_NAME} className="sidebar-brand-svg" />}
        items={PRIMARY_NAV_ITEMS}
        activeId={activePrimaryId}
        collapsed={collapsed}
        onSelect={setActivePrimaryId}
        onToggleCollapse={() => setCollapsed((prev) => !prev)}
      />
      <div className="workspace-column">
        <SubNavBar items={subItems} activeId={activeSubId} onSelect={handleSelectSub} />
        <main
          className="workspace-stage"
          data-route={activeSubId ? `${activePrimaryId}:${activeSubId}` : activePrimaryId}
          aria-label={activeSub?.label ?? activePrimary?.label ?? ""}
        >
          {activePrimaryId === "compliance" && activeSubId === "cas-check" && (
            <CasCheckView />
          )}
          {activePrimaryId === "compliance" && activeSubId === "regulations" && (
            <RegulationLibraryView />
          )}
        </main>
      </div>
    </div>
  );
}

export default App;
