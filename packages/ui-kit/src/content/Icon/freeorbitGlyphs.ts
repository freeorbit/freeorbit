/**
 * The Freeorbit look's own glyphs (D-DS-174), hand-drawn on Lucide's 24px grid
 * and stroke so they sit beside the icons that stay Lucide (D-DS-169). Each is
 * keyed by the concept it draws, and only the Freeorbit look shows it; Breeze
 * keeps Lucide's. tools/design/icons.mjs reads this file too, so the frames
 * draw the same shapes.
 *
 * A shape is [tag, attributes, children?], with SVG's own attribute names;
 * a group, `g`, holds its shapes as children.
 */
import type { IconName } from "./Icon.tsx";

export type GlyphShape = readonly [tag: "path" | "rect" | "circle" | "ellipse" | "g", attrs: Readonly<Record<string, string>>, children?: readonly GlyphShape[]];

const DOT = { fill: "currentColor", stroke: "none" } as const;

export const FREEORBIT_GLYPHS = {
  /** An envelope rising on an orbit: mail, and the Uplink plugin. */
  mail: [
    ["rect", { x: "2", y: "8.5", width: "15.5", height: "12", rx: "2" }],
    ["path", { d: "m2 11 7.75 4.5 7.75-4.5" }],
    ["path", { d: "M21.5 11.5A9.5 8 0 0 0 12 3.5" }],
    ["circle", { cx: "12", cy: "3.5", r: "1.7", ...DOT }],
  ],
  /** A dish taking the satellite's signal: Downlink, data requests. */
  dataRequests: [
    ["path", { d: "M2.5 10.5a9.5 9.5 0 0 0 11 11Z" }],
    ["path", { d: "m8 16 3.3-3.3" }],
    ["circle", { cx: "18.5", cy: "5.5", r: "2.5" }],
    ["path", { d: "M15.6 8.4 13.6 10.4" }],
  ],
  /** A constellation of four stars: the catalog. */
  catalog: [
    ["path", { d: "M5 6.5 13 4l6 7.5L9 18.5", "stroke-width": "1.25", opacity: "0.6" }],
    ["circle", { cx: "5", cy: "6.5", r: "2", ...DOT }],
    ["circle", { cx: "13", cy: "4", r: "2", ...DOT }],
    ["circle", { cx: "19", cy: "11.5", r: "2.5", ...DOT }],
    ["circle", { cx: "9", cy: "18.5", r: "2", ...DOT }],
  ],
  /** One four-point star, in the star yellow (D-DS-175): the assistant. */
  assistant: [
    ["path", { d: "M11 4c.7 5 3.8 8.3 8.5 9-4.7.7-7.8 4-8.5 9-.7-5-3.8-8.3-8.5-9 4.7-.7 7.8-4 8.5-9Z" }],
    ["circle", { cx: "19.5", cy: "4.5", r: "1.4", ...DOT }],
  ],
  /** A satellite round its planet: running. Where a busy mark turns, the whole glyph turns. */
  running: [
    ["circle", { cx: "12", cy: "12", r: "8.5", opacity: "0.35" }],
    ["path", { d: "M12 3.5A8.5 8.5 0 0 0 5.2 6.9" }],
    ["circle", { cx: "12", cy: "12", r: "2.4", ...DOT }],
    ["circle", { cx: "12", cy: "3.5", r: "2.2", ...DOT }],
  ],
  /** A transfer from one planet to the next: moving mail. */
  move: [
    ["circle", { cx: "5.5", cy: "18", r: "3" }],
    ["circle", { cx: "19", cy: "6.5", r: "2.8" }],
    ["path", { d: "M6.3 14.3C7.4 9.6 10 7.1 14.4 6.6" }],
    ["path", { d: "m12.3 4.5 2.1 2.1-2 2.2" }],
  ],
  /** A ringed planet, arrived: Finish. */
  finish: [
    [
      "g",
      { transform: "rotate(-25 12 12)" },
      [
        ["path", { d: "M2 12a10 3.5 0 0 0 20 0" }],
        ["path", { d: "M2 12a10 3.5 0 0 1 5.47-2M16.53 10A10 3.5 0 0 1 22 12" }],
      ],
    ],
    ["circle", { cx: "12", cy: "12", r: "5.5" }],
  ],
  /** A key with an orbit round its bow: passwords, and the Crosslink plugin (D-PW-014). */
  passwords: [
    ["circle", { cx: "8.5", cy: "9.5", r: "3.5" }],
    ["path", { d: "M11 12l9 9" }],
    ["path", { d: "m16 17 2.2-2.2M18.3 19.3l1.6-1.6" }],
    ["path", { d: "M2.5 13A7.5 7.5 0 0 1 13 3" }],
    ["circle", { cx: "13", cy: "3", r: "1.7", ...DOT }],
  ],
  /** A satellite parked on its orbit: the status bar, nothing running. */
  activity: [
    ["ellipse", { cx: "12", cy: "14", rx: "9.5", ry: "4.5" }],
    ["circle", { cx: "12", cy: "9.5", r: "2.4", ...DOT }],
  ],
} as const satisfies Partial<Record<IconName, readonly GlyphShape[]>>;

/** The window's own buttons (D-DS-173): not concepts, so not in the icon
 *  map. Each is drawn two ways, Freeorbit's own and Breeze's, after KDE's
 *  Breeze window buttons, with its thinner line. */
const THIN = { "stroke-width": "1.5" } as const;

export const WINDOW_GLYPHS = {
  minimize: {
    own: [["path", { d: "M6.5 12h11" }]],
    standard: [["path", { d: "m6.5 9.5 5.5 5.5 5.5-5.5", ...THIN }]],
  },
  maximize: {
    own: [["rect", { x: "6.5", y: "6.5", width: "11", height: "11", rx: "2.5" }]],
    standard: [["path", { d: "m6.5 14.5 5.5-5.5 5.5 5.5", ...THIN }]],
  },
  restore: {
    own: [
      ["rect", { x: "6.5", y: "9", width: "8.5", height: "8.5", rx: "2" }],
      ["path", { d: "M9.5 6.5h6A2.5 2.5 0 0 1 18 9v6" }],
    ],
    standard: [["path", { d: "M12 6.5 17.5 12 12 17.5 6.5 12Z", ...THIN }]],
  },
  close: {
    own: [["path", { d: "m7 7 10 10M17 7 7 17" }]],
    standard: [["path", { d: "m7 7 10 10M17 7 7 17", ...THIN }]],
  },
} as const satisfies Record<string, { own: readonly GlyphShape[]; standard: readonly GlyphShape[] }>;

export type WindowGlyphName = keyof typeof WINDOW_GLYPHS;

/** The SVG markup of one glyph's shapes, for a data URL. */
export function glyphMarkup(shapes: readonly GlyphShape[]): string {
  return shapes
    .map(([tag, attrs, children]) => {
      const a = Object.entries(attrs)
        .map(([k, v]) => `${k}="${v}"`)
        .join(" ");
      return children ? `<${tag} ${a}>${glyphMarkup(children)}</${tag}>` : `<${tag} ${a}/>`;
    })
    .join("");
}
