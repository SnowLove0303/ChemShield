import type { SubNavItem } from "../config/navigation";

export interface SubNavBarProps {
  items: readonly SubNavItem[];
  activeId: string;
  onSelect: (id: string) => void;
}

export function SubNavBar({ items, activeId, onSelect }: SubNavBarProps) {
  if (items.length === 0) {
    return null;
  }

  return (
    <nav className="subnav-bar" aria-label="二级导航">
      {items.map((item) => {
        const Icon = item.icon;
        const isActive = item.id === activeId;
        return (
          <button
            key={item.id}
            type="button"
            className="subnav-item"
            aria-current={isActive ? "page" : undefined}
            title={item.label}
            disabled={item.disabled}
            onClick={() => onSelect(item.id)}
          >
            {Icon && <Icon className="subnav-item-icon" size={15} strokeWidth={1.75} aria-hidden="true" />}
            <span className="subnav-item-label">{item.label}</span>
          </button>
        );
      })}
    </nav>
  );
}
