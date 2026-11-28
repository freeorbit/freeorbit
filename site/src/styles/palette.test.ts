import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

// The site and the app draw the same Freeorbit look (D-DS-163, D-DS-164): what
// people see before they download is what they get. This holds the colours
// both name the same in step (MOD-362).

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

/** The app look's values in the rules that open with `head`. */
function appBlock(css: string, head: string): Map<string, string> {
  const start = css.indexOf(head);
  assert.ok(start >= 0, `freeorbit.css has no rule ${head}`);
  const body = css.slice(css.indexOf("{", start) + 1, css.indexOf("}", start));
  return new Map([...body.matchAll(/--([a-z-]+):\s*(#[0-9a-f]{6})/gi)].map((m) => [m[1]!, m[2]!.toLowerCase()]));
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
  const dark = appBlock(app, ':root[data-look="freeorbit"] {');
  const light = appBlock(app, ':root[data-look="freeorbit"][data-appearance="light"] {');
  for (const [siteName, appName] of SHARED) {
    const pair = pairs.get(siteName);
    assert.ok(pair, `the site names no ${siteName}`);
    assert.equal(pair[1], dark.get(appName), `${siteName} dark differs from the app's ${appName}`);
    assert.equal(pair[0], light.get(appName), `${siteName} light differs from the app's ${appName}`);
  }
});
