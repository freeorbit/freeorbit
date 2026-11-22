import assert from "node:assert/strict";
import { test } from "node:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { deflateSync } from "node:zlib";

import { cut, pixels } from "./png.mjs";
import { accepted, differences, inForce, pairsToShow, takePictures } from "./snapshots.mjs";

const KEPT = { "Button: quiet": { picture: "a", decision: "D-DS-001" }, "Button: text": { picture: "b", decision: "D-DS-001" }, "Field: filled": { picture: "c", decision: "D-DS-001" } };

test("a changed, a new, and a dropped picture are each named", () => {
  const now = new Map([["Button: quiet", "a"], ["Button: text", "B"], ["Link: plain", "d"]]);
  assert.deepEqual(differences(KEPT, now), { changed: ["Button: text"], added: ["Link: plain"], gone: ["Field: filled"] });
});

test("an accept names its decision only on what changed", () => {
  const now = new Map([["Button: quiet", "a"], ["Button: text", "B"]]);
  assert.deepEqual(accepted(KEPT, now, "D-DS-002"), { "Button: quiet": KEPT["Button: quiet"], "Button: text": { picture: "B", decision: "D-DS-002" } });
});

test("an accept of one piece leaves the others as they were", () => {
  const now = new Map([["Button: text", "B"], ["Field: filled", "C"]]);
  assert.deepEqual(accepted(KEPT, now, "D-DS-002", "Field"), { ...KEPT, "Field: filled": { picture: "C", decision: "D-DS-002" } });
});

test("a change main has no picture of is paired with no before", () => {
  const onMain = new Map([["Button: text", "b"]]);
  assert.deepEqual(pairsToShow(["Link: plain", "Button: text"], onMain), [{ key: "Button: text", before: "2B", after: "2A" }]);
});

test("only a decision in force accepts", () => {
  const log = "| D-DS-002 | 2026-11-23 | Rings inside | Why | active |\n| D-DS-001 | 2026-11-01 | Old | Why | superseded |";
  assert.equal(inForce(log, "D-DS-002"), true);
  assert.equal(inForce(log, "D-DS-001"), false);
  assert.equal(inForce(log, undefined), false);
});

test("a PNG's filtered rows are read, and a box is cut from them", () => {
  const chunk = (type, body) => {
    const length = Buffer.alloc(4);
    length.writeUInt32BE(body.length);
    return Buffer.concat([length, Buffer.from(type), body, Buffer.alloc(4)]);
  };
  const head = Buffer.from([0, 0, 0, 2, 0, 0, 0, 2, 8, 2, 0, 0, 0]);
  // The second row is stored as its difference from the first (filter 2).
  const rows = Buffer.from([0, 10, 20, 30, 40, 50, 60, 2, 1, 1, 1, 2, 2, 2]);
  const png = Buffer.concat([Buffer.alloc(8), chunk("IHDR", head), chunk("IDAT", deflateSync(rows))]);
  assert.deepEqual([...cut(pixels(png), [1, 0, 1, 2])], [40, 50, 60, 42, 52, 62]);
});

// A gradient's dither follows where it is painted. Before each sample had a
// layer of its own, a sample added above changed the hash of those below.
test("a sample added above leaves the pictures below as they were", async () => {
  const root = mkdtempSync(join(tmpdir(), "freeorbit-snapshots-"));
  try {
    const dir = join(root, "docs/design/frames/app/gallery");
    mkdirSync(dir, { recursive: true });
    const sample = (title, style) => `<figure data-sample="${title}"><div data-drawn="" style="width:200px;${style}"></div></figure>`;
    const button = "height:31px;border-radius:5px;background:linear-gradient(#31363b,#24282c)";
    const below = [1, 2, 3, 4, 5, 6].map((n) => sample(`button ${n}`, button)).join("");
    const page = (piece, above) => `<!doctype html><body style="margin:0;background:#202326"><section data-piece="${piece}">${above}${below}</section></body>`;
    writeFileSync(join(dir, "alone.html"), page("Alone", ""));
    writeFileSync(join(dir, "shifted.html"), page("Shifted", sample("added", "height:18px")));
    const { samples } = await takePictures({ root });
    for (const n of [1, 2, 3, 4, 5, 6]) assert.equal(samples.get(`Shifted: button ${n}`), samples.get(`Alone: button ${n}`), `button ${n}`);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
