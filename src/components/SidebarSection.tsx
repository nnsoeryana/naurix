import { useState, type ReactNode } from "react";
import { IconChevron } from "./icons";

/** A sidebar group that folds its list away. The choice is a per-device UI preference, so it lives in localStorage. */
export function SidebarSection({ id, icon, label, count, action, children }: { id: string; icon: ReactNode; label: string; count: number; action: ReactNode; children: ReactNode }) {
  const key = `naurix.sidebar.${id}.collapsed`;
  const [collapsed, setCollapsed] = useState(() => {
    try {
      return localStorage.getItem(key) === "1";
    } catch {
      return false;
    }
  });
  const toggle = () => {
    setCollapsed(!collapsed);
    try {
      localStorage.setItem(key, collapsed ? "0" : "1");
    } catch {
      // Storage unavailable: the section still folds, it is just not remembered.
    }
  };

  return (
    <>
      <div className="flex items-center">
        <button className="flex flex-1 items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-left text-sm text-muted hover:bg-raised/60" onClick={toggle} aria-expanded={!collapsed}>
          {icon} {label}
          <IconChevron className={`text-faint ${collapsed ? "-rotate-90" : ""}`} />
          {collapsed && count > 0 && <span className="text-xs text-faint">{count}</span>}
        </button>
        {action}
      </div>
      {!collapsed && children}
    </>
  );
}
