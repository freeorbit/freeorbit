/**
 * The arithmetic and storage behind a pane handle (D-DS-042, D-DS-043), kept
 * apart from React so it can be tested on its own.
 */

/** How narrow and wide a pane may go, and how much room the other side keeps. */
export interface PaneLimits {
  min: number;
  max: number;
  /** The narrowest the panel beside may become. */
  keep: number;
}

/** A list beside its item (D-DS-043). */
export const LIST_LIMITS: PaneLimits = { min: 240, max: 600, keep: 480 };

/** The assistant panel beside the page, which keeps what it has at 1280 wide (D-DS-044). */
export const ASSISTANT_LIMITS: PaneLimits = { min: 280, max: 600, keep: 720 };

/** Pixels an arrow key moves a handle, and with Shift held. */
export const KEY_STEP = 16;
export const KEY_STEP_LARGE = 64;

/** The widest a pane may be in `room`, the space both panels share; never under `min`. */
export function widest(limits: PaneLimits, room: number): number {
  return Math.max(limits.min, Math.min(limits.max, room - limits.keep));
}

/** A width brought inside the limits, for the room there is now. */
export function fitWidth(width: number, limits: PaneLimits, room: number): number {
  return Math.round(Math.max(limits.min, Math.min(width, widest(limits, room))));
}

/**
 * The width a key asks for, or null for a key the handle does not take. An
 * arrow moves the edge the way it points, so on a panel's left edge (`start`)
 * Left widens it. `reset` is Enter's.
 */
export function keyWidth(
  key: string,
  shift: boolean,
  width: number,
  limits: PaneLimits,
  room: number,
  edge: "start" | "end",
): number | "reset" | null {
  const step = shift ? KEY_STEP_LARGE : KEY_STEP;
  const grow = edge === "end" ? 1 : -1;
  switch (key) {
    case "ArrowRight":
      return fitWidth(width + step * grow, limits, room);
    case "ArrowLeft":
      return fitWidth(width - step * grow, limits, room);
    case "Home":
      return limits.min;
    case "End":
      return widest(limits, room);
    case "Enter":
      return "reset";
    default:
      return null;
  }
}

const PREFIX = "freeorbit.pane.";

/** A key value store, such as `localStorage`; any call may throw. */
export interface WidthStore {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** The width kept for a screen, or null when none is kept or storage refuses. */
export function readWidth(store: WidthStore | undefined, id: string): number | null {
  try {
    const raw = store?.getItem(PREFIX + id);
    if (raw == null) return null;
    const width = Number(raw);
    return Number.isFinite(width) && width > 0 ? width : null;
  } catch {
    return null;
  }
}

/** Keeps a screen's width, or forgets it for null. Storage that refuses only loses the width. */
export function writeWidth(store: WidthStore | undefined, id: string, width: number | null): void {
  try {
    if (width == null) store?.removeItem(PREFIX + id);
    else store?.setItem(PREFIX + id, String(Math.round(width)));
  } catch {
    // A private or full store keeps the width for this run only.
  }
}

/** The window's local storage, or undefined where there is none or it refuses. */
export function windowStore(): WidthStore | undefined {
  try {
    return typeof localStorage === "undefined" ? undefined : localStorage;
  } catch {
    return undefined;
  }
}
