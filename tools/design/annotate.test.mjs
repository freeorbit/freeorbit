import assert from "node:assert/strict";
import { test } from "node:test";

import { boxArgs, checkSpec, fit, KINDS, legend } from "./annotate.mjs";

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
  assert.deepEqual(Object.keys(KINDS), ["look", "bug", "drift", "ok"]);
});
