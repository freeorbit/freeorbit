import assert from "node:assert/strict";
import { test } from "node:test";

import { boxArgs, checkSpec, fit, indexHtml, KINDS, legend, viewerHtml } from "./annotate.mjs";

test("a spec gets labels, numbers, and the look kind by default", () => {
  const spec = checkSpec({ pictures: [{ frame: "gm-accounts", boxes: [{ selector: ".task-tabs" }] }, { image: "x.png" }] });
  assert.equal(spec.out, ".cache/view/sheet.png");
  assert.deepEqual(spec.pictures.map((p) => p.label), ["A", "B"]);
  assert.deepEqual(spec.pictures[0].boxes[0], { n: 1, kind: "look", rect: undefined, selector: ".task-tabs", text: undefined, nth: 0 });
  assert.equal(spec.pictures[0].name, "gm-accounts");
});

test("a spec that cannot be drawn says what is wrong", () => {
  const bad = [
    [{}, /list of pictures/],
    [{ pictures: [{ label: "A", frame: "f" }, { label: "A", frame: "g" }] }, /Two pictures are labelled A/],
    [{ pictures: [{ frame: "f", image: "x.png" }] }, /a frame or an image/],
    [{ pictures: [{ frame: "f", boxes: [{ kind: "oops", rect: [0, 0, 1, 1] }] }] }, /kind "oops"/],
    [{ pictures: [{ frame: "f", boxes: [{ rect: [0, 0, 1] }] }] }, /four numbers/],
    [{ pictures: [{ frame: "f", boxes: [{}] }] }, /a selector or a rect/],
    [{ pictures: [{ image: "x.png", boxes: [{ selector: ".a" }] }] }, /screenshot, so its boxes are rects/],
  ];
  for (const [spec, message] of bad) assert.throws(() => checkSpec(spec), message);
});

test("a box is padded and kept inside the picture", () => {
  assert.deepEqual(fit([100, 50, 200, 30], 1280, 800), [96, 46, 304, 84]);
  assert.deepEqual(fit([0, 0, 1280, 800], 1280, 800), [2, 2, 1277, 797]);
});

test("each kind draws in its own colour, thin, with its number", () => {
  const args = boxArgs([{ n: 1, kind: "bug", rect: [10, 10, 50, 20] }, { n: 12, kind: "drift", rect: [100, 100, 50, 20] }], 1280, 800);
  assert.ok(args.includes(KINDS.bug.color) && args.includes(KINDS.drift.color));
  assert.equal(args[args.indexOf("-strokewidth") + 1], "2");
  assert.ok(args.includes("1") && args.includes("12"));
});

test("the legend lists only the kinds used, in a fixed order", () => {
  assert.deepEqual(legend([{ kind: "ok" }, { kind: "bug" }, { kind: "bug" }]), ["bug", "ok"]);
});

// A kind keeps its colour and word for good. A new kind adds its line here.
const FIXED = {
  look: ["#3b82f6", "look here"],
  bug: ["#ef4444", "bug"],
  drift: ["#f59e0b", "drift"],
  ok: ["#22c55e", "fine"],
  new: ["#a855f7", "new or changed"],
};

test("every kind keeps its colour and word, and each colour is one kind's", () => {
  assert.deepEqual(Object.keys(KINDS), Object.keys(FIXED), "a kind was added, removed, or moved; add new kinds at the end, and to FIXED");
  for (const [kind, [color, word]] of Object.entries(FIXED)) {
    assert.equal(KINDS[kind].color, color, kind);
    assert.equal(KINDS[kind].word, word, kind);
    assert.ok(KINDS[kind].use, `${kind} says when to use it`);
  }
  const colors = Object.values(KINDS).map((k) => k.color.toLowerCase());
  assert.equal(new Set(colors).size, colors.length, "two kinds share a colour");
});

test("the server's root sends the pane on to the newest sheet", () => {
  const page = indexHtml("question sheet.html");
  assert.match(page, /http-equiv="refresh" content="0; url=question%20sheet\.html"/);
  assert.match(page, /<a href="question%20sheet\.html">/);
});

test("the pane's page puts the pictures two to a row, in order", () => {
  const page = viewerHtml(
    [{ label: "A", name: "gm-accounts" }, { label: "B", name: "the app" }],
    ["/x/sheet-A.png", "/x/sheet-B.png"],
  );
  assert.match(page, /grid-template-columns: repeat\(2, minmax\(0, 1fr\)\)/);
  assert.ok(page.indexOf("sheet-A.png") < page.indexOf("sheet-B.png"));
  assert.match(page, /alt="A gm-accounts"/);
});
