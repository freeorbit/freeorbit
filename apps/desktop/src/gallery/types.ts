import type { CSSProperties, ReactNode } from "react";

/** A state a still page draws with `data-show` (D-DS-109). */
export type Shown = "hover" | "pressed" | "focus" | "hover pressed";

/** What opens a piece that starts closed: a click, or words typed and left. */
export type Act = { click: string } | { type: [selector: string, words: string] };

/**
 * One drawing of a piece: one form, in one state. A selector finds an element
 * inside the drawing by tag, role, or attribute, never by a class, since the
 * app's class names differ from the frames'. "" is the piece's own element.
 */
export interface Sample {
  title: string;
  node: ReactNode;
  show?: [selector: string, state: Shown];
  act?: Act[];
  /** How many of the sheet's four columns it takes. */
  span?: 2 | 3 | 4;
  /** The room the drawing gets, for a piece that fills or opens over its box. Layout only. */
  box?: CSSProperties;
}

/** One piece's samples, named as its folder in the ui-kit and its heading in docs/design/pieces. */
export interface PieceSamples {
  piece: string;
  samples: Sample[];
}

/** One gallery screen, which fits the window at 1280 by 800. */
export interface Sheet {
  id: string;
  title: string;
  pieces: PieceSamples[];
}

/** The four states every piece you can point at and focus is drawn in. */
export function states(title: string, node: ReactNode, pressed: Shown = "pressed", at = "", focusAt = at): Sample[] {
  return [
    { title, node },
    { title: `${title}, hover`, node, show: [at, "hover"] },
    { title: `${title}, pressed`, node, show: [at, pressed] },
    { title: `${title}, focus`, node, show: [focusAt, "focus"] },
  ];
}

export const nothing = () => {};
