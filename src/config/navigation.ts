import type { LucideIcon } from "lucide-react";
import { BookMarked, FileCheck2, FlaskConical, FolderKanban, Scale } from "lucide-react";

export const APP_BRAND_NAME = "ChemShield";

export type NavSection = "top" | "bottom";

export interface SubNavItem {
  id: string;
  label: string;
  icon?: LucideIcon;
  disabled?: boolean;
}

export interface NavItem {
  id: string;
  label: string;
  section: NavSection;
  icon: LucideIcon;
  disabled?: boolean;
  subItems?: readonly SubNavItem[];
}

export const PRIMARY_NAV_ITEMS: readonly NavItem[] = [
  {
    id: "compliance",
    label: "合规筛查",
    section: "top",
    icon: FlaskConical,
    subItems: [
      { id: "cas-check", label: "CAS输入与核查报告", icon: FileCheck2 },
      { id: "records", label: "项目记录", icon: FolderKanban },
      { id: "regulations", label: "法规库", icon: Scale },
      { id: "enterprise-docs", label: "企业法规库", icon: BookMarked },
    ],
  },
];
