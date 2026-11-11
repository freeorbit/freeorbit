import assert from "node:assert/strict";
import { test } from "node:test";

import { replyBlocks, replySpans } from "./replyBlocks.ts";

const plain = (text: string) => [{ text, bold: false }];

test("a paragraph keeps its bold words", () => {
  assert.deepEqual(replySpans("Both **Tuta** and **Proton**."), [
    { text: "Both ", bold: false },
    { text: "Tuta", bold: true },
    { text: " and ", bold: false },
    { text: "Proton", bold: true },
    { text: ".", bold: false },
  ]);
});

test("half-written bold stays as words", () => {
  assert.deepEqual(replySpans("Both **Tu"), plain("Both **Tu"));
  assert.deepEqual(replySpans("**a** b **c"), [
    { text: "a", bold: true },
    { text: " b **c", bold: false },
  ]);
});

test("headings, lists, and paragraphs come apart", () => {
  const blocks = replyBlocks("Intro\n\n## Worth checking\n- one\n* two\n\n1. first\n2) second");
  assert.deepEqual(
    blocks.map((block) => block.kind),
    ["paragraph", "heading", "bullets", "numbered"],
  );
  assert.equal(blocks[2].kind === "bullets" && blocks[2].items.length, 2);
  assert.equal(blocks[3].kind === "numbered" && blocks[3].items.length, 2);
});

test("a table needs its rule line", () => {
  const [table] = replyBlocks("| | Proton | Tuta |\n| --- | --- | :--: |\n| Own domain | Paid | **Paid** |\nAfter");
  assert.equal(table.kind, "table");
  if (table.kind === "table") {
    assert.equal(table.head.length, 3);
    assert.deepEqual(table.rows[0][2], [{ text: "Paid", bold: true }]);
  }
  assert.equal(replyBlocks("a | b\nno rule here")[0].kind, "paragraph");
});

test("a table still being written is not lost", () => {
  assert.equal(replyBlocks("| a | b |")[0].kind, "paragraph");
  const [table] = replyBlocks("| a | b |\n| --- | --- |");
  assert.equal(table.kind === "table" && table.rows.length, 0);
});

test("links, images, and markup stay as words", () => {
  const text = "[click](https://example.test) ![x](https://example.test/a.png) <img src=x onerror=alert(1)>";
  assert.deepEqual(replyBlocks(text), [{ kind: "paragraph", spans: plain(text) }]);
});

test("an empty reply has no blocks", () => {
  assert.deepEqual(replyBlocks(" \n\n"), []);
});
