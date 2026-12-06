import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

// The site and the app draw the same Freeorbit look (D-DS-200, D-DS-164): what
// people see before they download is what they get. This holds the colours
// both name the same in step (MOD-362). Where the app's dark value is glass,
// rgb() with an alpha over the sky, the site's is that glass over the plain
// page, as the app's own opaque fills are (D-DS-204).

const root = new URL("../../../", import.meta.url);
const site = readFileSync(new URL("site/src/styles/tokens.css", root), "utf8");
const app = readFileSync(new URL("packages/ui-kit/src/looks/freeorbit.css", root), "utf8");

/** The site's light-dark() pairs, by token name. */
function sitePairs(css: string): Map<string, [string, string]> {
  const pairs = new Map<string, [string, string]>();
  for (const m of css.matchAll(/--([a-z-]+):\s*light-dark\((#[0-9a-f]{6}),\s*(#[0-9a-f]{6})\)/gi)) {
    pairs.set(m[1]!, [m[2]!.toLowerCase(), m[3]!.toLowerCase()]);
  }
  return pairs;
}

/** The app look's values in the rules that open with `head`: a hex, or glass as `rgb(r g b / a%)`. */
function appBlock(css: string, head: string): Map<string, string> {
  const start = css.indexOf(head);
  assert.ok(start >= 0, `freeorbit.css has no rule ${head}`);
  const body = css.slice(css.indexOf("{", start) + 1, css.indexOf("}", start));
  const values = [...body.matchAll(/--([a-z-]+):\s*(#[0-9a-f]{6}|rgb\(\d+ \d+ \d+ \/ \d+%\))/gi)];
  return new Map(values.map((m) => [m[1]!, m[2]!.toLowerCase()]));
}

const hex = (rgb: number[]) => `#${rgb.map((v) => v.toString(16).padStart(2, "0")).join("")}`;
const channels = (value: string) => [1, 3, 5].map((i) => parseInt(value.slice(i, i + 2), 16));

/** An app value as the site draws it: a hex as it is, glass laid over the page. */
function overPage(value: string | undefined, page: string): string | undefined {
  const glass = value?.match(/^rgb\((\d+) (\d+) (\d+) \/ (\d+)%\)$/);
  if (!glass) return value;
  const alpha = Number(glass[4]) / 100;
  return hex(channels(page).map((under, i) => Math.round(Number(glass[i + 1]) * alpha + under * (1 - alpha))));
}

// The site's name, then the app's, for every colour both draw.
const SHARED: [string, string][] = [
  ["color-page", "color-bg"],
  ["color-page-raised", "color-shell"],
  ["color-surface", "color-surface"],
  ["color-line-input", "color-line-input"],
  ["color-text", "color-text"],
  ["color-text-secondary", "color-text-secondary"],
  ["color-text-muted", "color-text-muted"],
  ["color-text-faint", "color-text-faint"],
  ["color-accent", "color-accent"],
  ["color-on-accent", "color-on-accent"],
  ["color-done", "color-status-done"],
  ["color-progress", "color-status-progress"],
  ["color-waiting", "color-status-waiting"],
  ["color-failed", "color-status-failed"],
];

test("the site and the app hold the same Freeorbit colours, light and dark (MOD-362)", () => {
  const pairs = sitePairs(site);
  // A new install's dark: the look's rule, then its default accent, Amber (D-DS-203).
  const dark = new Map([
    ...appBlock(app, ':root[data-look="freeorbit"] {'),
    ...appBlock(app, ':root[data-look="freeorbit"][data-accent="amber"] {'),
  ]);
  // And its light, Daylight, with Amber's light rule (D-DS-211, D-DS-212).
  const light = new Map([
    ...appBlock(app, ':root[data-look="freeorbit"][data-appearance="light"] {'),
    ...appBlock(app, ':root[data-look="freeorbit"][data-appearance="light"][data-accent="amber"] {'),
  ]);
  for (const [siteName, appName] of SHARED) {
    const pair = pairs.get(siteName);
    assert.ok(pair, `the site names no ${siteName}`);
    assert.equal(pair[1], overPage(dark.get(appName), dark.get("color-bg")!), `${siteName} dark differs from the app's ${appName}`);
    assert.equal(pair[0], overPage(light.get(appName), light.get("color-bg")!), `${siteName} light differs from the app's ${appName}`);
  }
});

test("Solid panels draws each glass fill as that glass over the plain page, dark and light (D-DS-213, TEST-085)", () => {
  const rows: [string, string][] = [
    [':root[data-look="freeorbit"] {', ':root[data-look="freeorbit"][data-panels="solid"]:not([data-appearance="light"]) {'],
    [':root[data-look="freeorbit"][data-appearance="light"] {', ':root[data-look="freeorbit"][data-panels="solid"][data-appearance="light"] {'],
  ];
  for (const [glassHead, solidHead] of rows) {
    const glass = appBlock(app, glassHead);
    const solid = appBlock(app, solidHead);
    for (const name of ["color-shell", "color-surface", "color-surface-raised"]) {
      assert.equal(solid.get(name), overPage(glass.get(name), glass.get("color-bg")!), `${solidHead} ${name}`);
    }
  }
});

test("the site's hero sky is the app's (D-DS-207)", () => {
  const sky = (css: string) => css.match(/^ {2}--sky: ([\s\S]*?\));$/m)?.[1];
  assert.ok(sky(app), "freeorbit.css has no --sky");
  assert.equal(sky(site), sky(app));
});
