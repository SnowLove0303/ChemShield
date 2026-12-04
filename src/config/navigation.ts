import type { LucideIcon } from "lucide-react";
import { FlaskConical, FolderKanban, Scale, Settings } from "lucide-react";

export type NavSection = "top" | "bottom";

export interface NavItem {
  id: string;
  label: string;
  section: NavSection;
  icon: LucideIcon;
  disabled?: boolean;
}

export const PRIMARY_NAV_ITEMS: readonly NavItem[] = [
  { id: "compliance", label: "合规筛查", section: "top", icon: FlaskConical },
  { id: "records", label: "项目记录", section: "top", icon: FolderKanban },
  { id: "regulations", label: "法规库", section: "top", icon: Scale },
  { id: "settings", label: "系统设置", section: "bottom", icon: Settings },
];
