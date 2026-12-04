import type { ReactNode } from "react";
import { PanelLeftClose, PanelLeftOpen } from "lucide-react";
import type { NavItem } from "../config/navigation";

export interface SidebarNavProps {
  brandSlot?: ReactNode;
  brandName?: string;
  items: readonly NavItem[];
  activeId: string;
  collapsed: boolean;
  onSelect: (id: string) => void;
  onToggleCollapse: () => void;
}

export function SidebarNav({
  brandSlot,
  brandName,
  items,
  activeId,
  collapsed,
  onSelect,
  onToggleCollapse,
}: SidebarNavProps) {
  const topItems = items.filter((item) => item.section === "top");
  const bottomItems = items.filter((item) => item.section === "bottom");

  const renderItem = (item: NavItem) => {
    const Icon = item.icon;
    const isActive = item.id === activeId;
    return (
      <button
        key={item.id}
        type="button"
        className="nav-item"
        aria-current={isActive ? "page" : undefined}
        aria-label={item.label}
        title={item.label}
        disabled={item.disabled}
        onClick={() => onSelect(item.id)}
      >
        <Icon className="nav-item-icon" size={18} strokeWidth={1.75} aria-hidden="true" />
        {!collapsed && <span className="nav-item-label">{item.label}</span>}
      </button>
    );
  };

  const hasBrand = !collapsed && Boolean(brandSlot || brandName);

  return (
    <aside
      className="sidebar-rail"
      aria-label="主导航"
      data-collapsed={collapsed ? "true" : "false"}
    >
      <div className="sidebar-header" data-has-brand={hasBrand ? "true" : "false"}>
        {hasBrand && (
          <div className="sidebar-brand" title={brandName}>
            {brandSlot ?? brandName}
          </div>
        )}
        <button
          type="button"
          className="sidebar-toggle"
          aria-expanded={!collapsed}
          aria-label={collapsed ? "展开导航" : "收起导航"}
          title={collapsed ? "展开导航" : "收起导航"}
          onClick={onToggleCollapse}
        >
          {collapsed ? (
            <PanelLeftOpen size={16} strokeWidth={1.75} aria-hidden="true" />
          ) : (
            <PanelLeftClose size={16} strokeWidth={1.75} aria-hidden="true" />
          )}
        </button>
      </div>

      <nav className="sidebar-group" aria-label="业务导航">
        {topItems.map(renderItem)}
      </nav>

      {bottomItems.length > 0 && (
        <nav className="sidebar-group sidebar-group-bottom" aria-label="系统导航">
          {bottomItems.map(renderItem)}
        </nav>
      )}
    </aside>
  );
}
