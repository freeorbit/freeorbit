import { useCallback, useRef } from "react";

/** True while more of a scroll area is below its cut, past a 2-pixel rounding slack (TEST-034). */
export function hasMoreBelow(top: number, height: number, scrollHeight: number): boolean {
  return top + height < scrollHeight - 2;
}

/**
 * A ref for a scroll area that marks it `data-more` while more of it is below
 * the cut, so tokens.css fades its bottom edge (D-DS-038). The mark follows
 * scrolling, resizing, and content that grows or shrinks.
 */
export function useScrollFade<T extends HTMLElement>(): (node: T | null) => void {
  const cleanup = useRef<(() => void) | null>(null);
  return useCallback((node: T | null) => {
    cleanup.current?.();
    cleanup.current = null;
    if (!node) return;
    const mark = () => {
      const more = hasMoreBelow(node.scrollTop, node.clientHeight, node.scrollHeight);
      if (more) node.dataset.more = "true";
      else delete node.dataset.more;
    };
    mark();
    node.addEventListener("scroll", mark, { passive: true });
    const resized = new ResizeObserver(mark);
    resized.observe(node);
    const changed = new MutationObserver(mark);
    changed.observe(node, { childList: true, subtree: true, characterData: true });
    cleanup.current = () => {
      node.removeEventListener("scroll", mark);
      resized.disconnect();
      changed.disconnect();
    };
  }, []);
}
