import assert from "node:assert/strict";
import { test } from "node:test";

import { dropDialogs, knownIcons, pageScript, parseReach, renameClasses, splice, styledData, unwrapPage } from "./frame-capture.mjs";

test("a row's Reach is its scenario and run steps, framed or not", () => {
  const framed = '| `gm-guides-edit` | GM-40 | `gmail-gtab-review › go #/plugins/uplink/accounts › click "Edit 3"` | Edit on 3 ticked guides. |';
  assert.deepEqual(parseReach(framed), { scenario: "gmail-gtab-review", steps: ["go #/plugins/uplink/accounts", 'click "Edit 3"'] });
  const unframed = "| `app-paused-resume` | `app-paused-resume › go #/catalog` | Resume chosen. |";
  assert.equal(parseReach(unframed).scenario, "app-paused-resume");
  assert.throws(() => parseReach("| `app-paused-resume` | `app-paused-resume` | No steps. |"));
});

test("the icons a frame can draw come from icons.css", () => {
  assert.deepEqual(knownIcons(".i { width: 16px; }\n.i-mail { --i: var(--i-mail); }\n.i-building-2 { --i: x; }\n"), ["mail", "building-2"]);
});

test("a module class takes its owner file's frame name; other classes stay", () => {
  const owners = { abcde: "/w/plugins/downlink/ui/src/pages/requests/Requests.module.css", fghij: "/w/packages/ui-kit/src/content/Pill/Pill.module.css" };
  const html = '<div class="_panel_abcde_3 keep _pill_fghij_1 _gone_zzzzz_9"></div><span class="_gone_zzzzz_2"></span>';
  assert.equal(renameClasses(html, owners), '<div class="dr-Requests-panel keep fo-Pill-pill"></div><span></span>');
});

test("a page wrapper gives way when it starts with the header or repeats main's class", () => {
  assert.equal(unwrapPage('<div class="app-Catalog-page"><header>H</header><p>x</p></div>'), "<header>H</header><p>x</p>");
  assert.equal(unwrapPage('<div class="app-Gallery-page"><h1>G</h1></div>', ["app-Gallery-page"]), "<h1>G</h1>");
  assert.equal(unwrapPage('<div class="dr-Requests-page"><p>x</p></div>'), '<div class="dr-Requests-page"><p>x</p></div>');
});

test("the markup replaces main, or the assistant panel's inside alone", () => {
  const frame = '<body>\n<main class="content">\nold</main>\n<aside class="ai-panel fo-AssistantPanel-panel">\n<aside>inner</aside>\n</aside>\n</body>';
  const main = splice(frame, "<div>a</div><div>b</div>");
  assert.match(main, /<main class="content">\n<div>a<\/div>\n<div>b<\/div>\n<\/main>/);
  assert.match(main, /<aside>inner<\/aside>/);
  const panel = splice(frame, "<p>new</p>", "panel");
  assert.match(panel, /<aside class="ai-panel fo-AssistantPanel-panel">\n<p>new<\/p>\n<\/aside>\n<\/body>/);
  assert.match(panel, /<main class="content">\nold<\/main>/);
});

// The page script is sent as one line, so a line comment would cut off the
// rest of it (CH-45): it holds block comments only.
test("the page script still runs when joined onto one line", () => {
  const script = pageScript("main", new Set(["circle"])).replace(/\n/g, " ");
  assert.doesNotThrow(() => new Function(`return ${script}`));
  assert.doesNotMatch(script, /(^|[^:])\/\/ /);
});

test("a data attribute the styles read is kept, so a swatch keeps its colour", () => {
  assert.deepEqual(styledData(".dot[data-swatch=\"blue\"] { } :root[data-look] .x { } [data-swatch] { }"), ["data-look", "data-swatch"]);
  const script = pageScript("main", new Set(["circle"]), ["data-swatch"]);
  assert.match(script, /"data-swatch"/);
  assert.match(script, /"data-index"/);
});

test("a captured dialog replaces the drawn one after main, which would cover it", () => {
  const frame = '<main class="content">old</main>\n\n<div class="fo-ConfirmDialog-overlay">\n  <div class="fo-ConfirmDialog-dialog"><div>Drawn</div></div>\n</div>\n<script src="shell.js"></script>';
  const out = splice(frame, '<div class="fo-ConfirmDialog-overlay"><div class="fo-ConfirmDialog-dialog">App</div></div>');
  assert.equal((out.match(/Dialog-overlay/g) ?? []).length, 1);
  assert.match(out, /App/);
  assert.doesNotMatch(out, /Drawn/);
  assert.match(out, /<script src="shell.js">/);
  assert.equal(dropDialogs("<p>kept</p>"), "<p>kept</p>");
  assert.match(splice(frame, "<p>page</p>"), /Drawn/);
});
