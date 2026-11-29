import { useCallback, useEffect, useState } from "react";

/** Where the choice is kept, beside the panes' widths in the window's storage. */
const KEY = "freeorbit.sidebar.collapsed";

/** Whether the window's storage says the sidebar was left collapsed. */
export function readCollapsed(): boolean {
  try {
    return localStorage.getItem(KEY) === "1";
  } catch {
    return false;
  }
}

/** Keeps the choice for the next start; expanded, the default, keeps nothing. */
export function keepCollapsed(collapsed: boolean) {
  try {
    if (collapsed) localStorage.setItem(KEY, "1");
    else localStorage.removeItem(KEY);
  } catch {
    // A store that refuses keeps the choice for this run only.
  }
}

type Key = Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey" | "shiftKey">;

/** Whether F9 alone, as in Dolphin and Files, or Ctrl+B (Cmd+B on macOS) alone was pressed. */
export function isToggleKey(event: Key): boolean {
  if (event.altKey || event.shiftKey) return false;
  if (event.key === "F9") return !event.ctrlKey && !event.metaKey;
  return (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "b";
}

/** Inputs that take no typing, so the toggle's keys still work in them. */
const NOT_TYPED = new Set(["button", "checkbox", "radio", "range", "submit", "reset", "color", "file", "image"]);

type Typed = { tagName?: unknown; type?: string; isContentEditable?: boolean };

/** Whether keys pressed in this element are typing, so the toggle leaves them alone. */
export function isTextField(target: EventTarget | Typed | null): boolean {
  const element = target as Typed | null;
  if (typeof element?.tagName !== "string") return false;
  if (element.isContentEditable) return true;
  if (element.tagName === "TEXTAREA" || element.tagName === "SELECT") return true;
  return element.tagName === "INPUT" && !NOT_TYPED.has((element.type || "text").toLowerCase());
}

/**
 * Whether the sidebar is collapsed to its rail, and the toggle (APP-25.10,
 * D-DS-181): its button in the status bar, F9, or Ctrl+B, outside a text
 * field. The choice stays after a restart.
 */
export function useSidebarCollapsed(): [boolean, () => void] {
  const [collapsed, setCollapsed] = useState(readCollapsed);
  const toggle = useCallback(() => setCollapsed((was) => !was), []);

  useEffect(() => keepCollapsed(collapsed), [collapsed]);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (!isToggleKey(event) || isTextField(event.target)) return;
      event.preventDefault();
      toggle();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [toggle]);

  return [collapsed, toggle];
}
