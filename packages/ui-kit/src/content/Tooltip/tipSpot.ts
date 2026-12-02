import type { CSSProperties } from "react";

/** The piece's box on screen, as `getBoundingClientRect` gives it. */
export type PieceBox = { left: number; right: number; top: number; bottom: number };

/**
 * Where a shown line goes, from its piece's box and the window's size
 * (MOD-341, TEST-066). A piece in the window's right half lines the line up
 * with its right edge, so it stays in view; `below` puts it under the piece.
 */
export function tipSpot(box: PieceBox, window: { width: number; height: number }, place: "above" | "below"): CSSProperties {
  const right = box.left > window.width / 2;
  return {
    left: right ? "auto" : box.left,
    right: right ? window.width - box.right : "auto",
    top: place === "below" ? `calc(${box.bottom}px + var(--space-1))` : "auto",
    bottom: place === "below" ? "auto" : `calc(${window.height - box.top}px + var(--space-1))`,
  };
}

/** Whether a key closes a shown line: Escape does (MOD-341). */
export function closesTip(key: string): boolean {
  return key === "Escape";
}
