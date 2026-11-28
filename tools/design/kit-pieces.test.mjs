import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { test } from "node:test";

import { frameIcons, page, pretty, screen } from "./kit-pieces.mjs";

test("an icon is written the frames' way, by the name icons.css knows", () => {
  const svg = '<svg xmlns="x" class="lucide lucide-circle-exclamation-point lucide-circle-alert fo-Icon-icon fo-Icon-medium" aria-hidden="true"><path d="M1"/></svg>';
  assert.deepEqual(frameIcons(`<b>${svg}</b>`, new Set(["circle-alert"])), { html: '<b><span class="i i-circle-alert md"></span></b>', used: ["circle-alert"] });
  assert.deepEqual(frameIcons(svg.replace("fo-Icon-medium", "fo-Icon-small")).used, ["circle-exclamation-point"]);
  // D-DS-153: a tone's class stays on the span, so the frame draws the mark's color.
  assert.equal(frameIcons(svg.replace("fo-Icon-medium", "fo-Icon-small fo-Icon-waiting"), new Set(["circle-alert"])).html, '<span class="i i-circle-alert fo-Icon-waiting"></span>');
  assert.equal(frameIcons("<svg class=\"chart\"><path/></svg>").html, "<svg class=\"chart\"><path/></svg>");

  // D-DS-174: a look's own glyph beside the Lucide one is dropped, since icons.css paints it.
  const own = '<svg class="fo-Icon-icon fo-Icon-small fo-Icon-own" data-own-glyph=""><circle/></svg>';
  assert.equal(frameIcons(`${svg}${own}`, new Set(["circle-alert"])).html, '<span class="i i-circle-alert md"></span>');
});

test("the HTML to copy has one element a line, indented, and the page escapes it", () => {
  assert.equal(pretty('<label class="a"><input type="checkbox"/><span>Ada</span></label>'), '<label class="a">\n  <input type="checkbox"/>\n  <span>\n    Ada\n  </span>\n</label>');
  const drawn = '<div data-sheet="buttons"><figure data-sample="quiet"><div data-drawn=""><button>Go</button></div></figure></div>';
  const html = page({ mainClass: "app-Gallery-page", sheets: [{ id: "buttons", html: drawn, samples: [{ piece: "Button", title: "quiet", html: "<button>Go</button>" }] }] });
  assert.match(html, /<main class="app-Gallery-page" data-gallery>/);
  assert.match(html, /<div data-drawn=""><button>Go<\/button><\/div>/);
  assert.match(html, /&lt;button&gt;\n {2}Go\n&lt;\/button&gt;/);
});

test("a sheet's screen is a frame with no shell, linking the frames' styles in their order", () => {
  const html = screen("app-Gallery-page", { id: "buttons", html: "<p>Buttons</p>" });
  assert.match(html, /<title>app-gallery-buttons<\/title>/);
  assert.match(html, /kit\.css[\s\S]*pages\.css[\s\S]*frame\.css/);
  assert.match(html, /<body data-shell="none">/);
});

test("every ui-kit piece is on the gallery", () => {
  const root = resolve(import.meta.dirname, "../..");
  const gallery = readFileSync(join(root, "docs/design/frames/shared/pieces.html"), "utf8");
  // An icon is written as a span there, so it keeps no class of its own.
  const missing = globSync("packages/ui-kit/src/**/*.module.css", { cwd: root })
    .map((file) => basename(file, ".module.css"))
    .filter((piece) => piece !== "Icon" && !gallery.includes(`fo-${piece}-`));
  assert.deepEqual(missing, [], "add a sample in apps/desktop/src/gallery");
});
