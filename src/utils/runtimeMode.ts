import { isTauri } from "@tauri-apps/api/core";

/**
 * SSOT runtime mode resolver:
 * - True when built in `web` mode (`VITE_APP_MODE === "web"`) OR running in a browser (`!isTauri()`).
 * - When true, UI locks down strictly to stateless CAS compliance screening (`CAS 输入与核查报告`)
 *   with zero access to project archives, enterprise docs, regulation manager, CAS lookup, or updater.
 */
export function isWebOnlyMode(
  overrides?: { isTauriRuntime?: boolean; appMode?: string },
): boolean {
  const viteMode =
    import.meta.env?.MODE === "web" || import.meta.env?.VITE_APP_MODE === "web"
      ? "web"
      : undefined;
  const mode = overrides?.appMode ?? viteMode;
  if (mode === "web") {
    return true;
  }
  const tauriFlag = overrides?.isTauriRuntime ?? isTauri();
  return !tauriFlag;
}
