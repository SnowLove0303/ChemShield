import { useState } from "react";
import { SidebarNav } from "./components/SidebarNav";
import { PRIMARY_NAV_ITEMS } from "./config/navigation";

export function App() {
  const [activeId, setActiveId] = useState<string>(PRIMARY_NAV_ITEMS[0].id);
  const [collapsed, setCollapsed] = useState<boolean>(false);

  const activeItem = PRIMARY_NAV_ITEMS.find((item) => item.id === activeId);

  return (
    <div className="app-shell">
      <SidebarNav
        items={PRIMARY_NAV_ITEMS}
        activeId={activeId}
        collapsed={collapsed}
        onSelect={setActiveId}
        onToggleCollapse={() => setCollapsed((prev) => !prev)}
      />
      <main
        className="workspace-stage"
        data-route={activeId}
        aria-label={activeItem?.label ?? ""}
      />
    </div>
  );
}

export default App;
