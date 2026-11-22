import assert from "node:assert/strict";
import { test } from "node:test";

import { frameIcons, page, pretty } from "./kit-pieces.mjs";

test("an icon is written the frames' way, by the name icons.css knows", () => {
  const svg = '<svg xmlns="x" class="lucide lucide-circle-exclamation-point lucide-circle-alert fo-Icon-icon fo-Icon-medium" aria-hidden="true"><path d="M1"/></svg>';
  assert.deepEqual(frameIcons(`<b>${svg}</b>`, new Set(["circle-alert"])), { html: '<b><span class="i i-circle-alert md"></span></b>', used: ["circle-alert"] });
  assert.deepEqual(frameIcons(svg.replace("fo-Icon-medium", "fo-Icon-small")).used, ["circle-exclamation-point"]);
  assert.equal(frameIcons("<svg class=\"chart\"><path/></svg>").html, "<svg class=\"chart\"><path/></svg>");
});

test("the HTML to copy has one element a line, indented, and the page escapes it", () => {
  assert.equal(pretty('<label class="a"><input type="checkbox"/><span>Ada</span></label>'), '<label class="a">\n  <input type="checkbox"/>\n  <span>\n    Ada\n  </span>\n</label>');
  const html = page([{ piece: "Button", title: "quiet", html: "<button>Go</button>" }]);
  assert.match(html, /<h2>Button<\/h2>/);
  assert.match(html, /<div class="sample-drawn"><button>Go<\/button><\/div>/);
  assert.match(html, /&lt;button&gt;\n {2}Go\n&lt;\/button&gt;/);
});
