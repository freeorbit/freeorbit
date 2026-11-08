import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";

import { checkCode, checkFrames, controlKey, cssRules, fieldClasses, frameControls, ownControls, rawControls } from "./controls.mjs";

/** A throwaway repo with the given files. */
function repo(files) {
  const root = mkdtempSync(join(tmpdir(), "controls-"));
  mkdirSync(join(root, "plugins"), { recursive: true });
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), text);
  }
  return root;
}

test("a framed rule with a pointer is a control, and one without is a box", () => {
  const css = `
    /* a box */
    .panel { border: 1px solid red; border-radius: 4px; }
    .next { border: 1px solid red; border-radius: 4px; cursor: pointer; }
    @media (max-width: 1100px) { .wide { border: 1px solid red; border-radius: 4px; cursor: pointer; } }`;
  assert.deepEqual(
    ownControls(css, new Set()).map((hit) => hit.selector),
    [".next", ".wide"],
  );
  assert.equal(cssRules(".a,\n.b { color: red; }")[0].selector, ".a, .b");
});

test("a frame written with the border token is still a frame", () => {
  const css = ".next { border: var(--border-width) solid var(--color-border); border-radius: var(--radius); cursor: pointer; }";
  assert.deepEqual(ownControls(css, new Set()).map((hit) => hit.selector), [".next"]);
});

test("a button drawn as words is a text button", () => {
  const css = ".more { border: 0; padding: 0; background: none; color: var(--color-accent); cursor: pointer; } .plain { border: 0; background: none; }";
  assert.deepEqual(ownControls(css, new Set()), [{ selector: ".more", kind: "text button" }]);
});

test("a framed class on an input is a text field", () => {
  const tsx = `<input className={styles.field} /> <textarea\n  className={styles.body} /> <div className={styles.box} />`;
  assert.deepEqual([...fieldClasses(tsx)].sort(), ["body", "field"]);
  const hits = ownControls(".field { border: 1px solid red; border-radius: 4px; }", fieldClasses(tsx));
  assert.deepEqual(hits, [{ selector: ".field", kind: "text field" }]);
});

test("the code check skips the ui-kit and honours the allow list", () => {
  const framed = ".next { border: 1px solid red; border-radius: 4px; cursor: pointer; }";
  const root = repo({
    "apps/desktop/src/Page.module.css": framed,
    "plugins/demo/ui/src/Page.module.css": framed,
    "packages/ui-kit/src/Button.module.css": framed,
  });
  assert.equal(checkCode(root, {}).length, 2);
  assert.deepEqual(
    checkCode(root, { "apps/desktop/src/Page.module.css .next": "the shell's own" }),
    ["plugins/demo/ui/src/Page.module.css: .next draws its own framed control. Use the ui-kit piece (CS-SHARE)."],
  );
});

test("a frame control's words and icons are read through nested spans", () => {
  const html = `<body><span class="btn small push"><span class="i i-arrow-up-down"></span>Reorder</span>
    <span class="btn push">Next: Wise<span class="i i-chevron-right"></span></span>
    <span class="small accent-text caret">Change category </span>
    <span class="btn small out">Open the form</span><script>"<span class=\\"btn\\">x</span>"</script></body>`;
  assert.deepEqual(frameControls(html), [
    { key: "Reorder", icons: "i-arrow-up-down" },
    { key: "Next:", icons: "i-chevron-right" },
    { key: "Change category", icons: "i-chevron-down" },
    { key: "Open the form", icons: "i-external-link" },
  ]);
  assert.equal(controlKey("Send 11 services"), "Send # services");
});

test("the frames check names a control drawn two ways", () => {
  const root = repo({
    "docs/design/frames/demo/start/a.html": `<span class="btn">Next: A<span class="i i-chevron-right"></span></span>`,
    "docs/design/frames/demo/start/b.html": `<span class="btn">Next: B</span>`,
  });
  assert.deepEqual(checkFrames(root, {}), ['"Next:" is drawn 2 ways: i-chevron-right in a; no icon in b.']);
  assert.deepEqual(checkFrames(root, { "Next:": "two controls" }), []);
});

test("a raw form control in a page is named with its line", () => {
  assert.deepEqual(rawControls(`<TextField />\n<input type="date" />\n<textarea />`), ["input:2", "textarea:3"]);
  const root = repo({ "plugins/demo/ui/src/Page.tsx": `<div>\n  <input type="checkbox" />\n</div>` });
  assert.deepEqual(checkCode(root, {}), ["plugins/demo/ui/src/Page.tsx:2: a raw <input>. Use TextField, TextArea, DateField, Checkbox, Radio, or Select (CS-SHARE)."]);
  assert.deepEqual(checkCode(root, { "plugins/demo/ui/src/Page.tsx <input>": "why" }), []);
});
