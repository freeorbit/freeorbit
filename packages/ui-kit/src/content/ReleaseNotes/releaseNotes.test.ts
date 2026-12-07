import assert from "node:assert/strict";
import { test } from "node:test";

import { notesSpans, readReleaseNotes } from "./releaseNotes.ts";

test("the template's notes read as a summary, headings, and lists", () => {
  const notes = "Faster scans.\nA clearer Move.\n\n### New\n- **Uplink:** Watch a folder.\n  It keeps watching after sleep.\n- Solid panels.\n\n### Fixed\n- The window keeps its size.";
  assert.deepEqual(readReleaseNotes(notes), [
    { kind: "paragraph", text: "Faster scans. A clearer Move." },
    { kind: "heading", text: "New" },
    { kind: "list", items: ["**Uplink:** Watch a folder. It keeps watching after sleep.", "Solid panels."] },
    { kind: "heading", text: "Fixed" },
    { kind: "list", items: ["The window keeps its size."] },
  ]);
});

test("notes with no markup, as 0.1.0's feed sent them, are one paragraph", () => {
  assert.deepEqual(readReleaseNotes("Faster scans, and a clearer Move step."), [{ kind: "paragraph", text: "Faster scans, and a clearer Move step." }]);
  assert.deepEqual(readReleaseNotes(""), []);
});

test("Windows line ends, a quote, and a line it does not know are kept as text", () => {
  assert.deepEqual(readReleaseNotes("> Pre-release.\r\n\r\n### New\r\n- One.\r\n<b>two</b>"), [
    { kind: "paragraph", text: "Pre-release." },
    { kind: "heading", text: "New" },
    { kind: "list", items: ["One."] },
    { kind: "paragraph", text: "<b>two</b>" },
  ]);
});

test("bold runs split out, and an unmatched ** stays as typed", () => {
  assert.deepEqual(notesSpans("**Uplink:** Watch a folder."), [
    { text: "Uplink:", bold: true },
    { text: " Watch a folder.", bold: false },
  ]);
  assert.deepEqual(notesSpans("2 ** 3"), [{ text: "2 ** 3", bold: false }]);
  assert.deepEqual(notesSpans("plain"), [{ text: "plain", bold: false }]);
});
