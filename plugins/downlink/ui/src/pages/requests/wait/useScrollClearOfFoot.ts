import { type RefObject, useEffect } from "react";

import styles from "../Requests.module.css";

/**
 * Scrolls `box` into view each time `open` changes to a value, clear of the
 * panel's action row, which is pinned over the end of the scroll box above the
 * breakpoint (Q-144). Below it the row is not pinned, and the box scrolls as is.
 */
export function useScrollClearOfFoot(box: RefObject<HTMLElement | null>, open: unknown) {
  useEffect(() => {
    const el = box.current;
    if (!open || !el) return;
    const foot = el.closest(`.${styles.panel}`)?.querySelector<HTMLElement>(`.${styles.actions}`);
    const pinned = foot && getComputedStyle(foot).position === "sticky";
    el.style.scrollMarginBottom = pinned ? `${foot.offsetHeight}px` : "";
    el.scrollIntoView({ block: "nearest" });
  }, [box, open]);
}
