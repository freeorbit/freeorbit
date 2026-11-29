import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { splitCue } from "./cue.ts";

test("a line splits into its label and its sentence, and a line with none is all sentence", () => {
  assert.deepEqual(splitCue("<c.label>Tell your contacts</c>\nPick who to tell."), { label: "Tell your contacts", sentence: "Pick who to tell." });
  assert.deepEqual(splitCue("Your email holds years of your life."), { label: null, sentence: "Your email holds years of your life." });
});

test("every line of the explainer's captions splits with no tag left in the sentence", () => {
  const vtt = readFileSync(new URL("../../../media/explainer.vtt", import.meta.url), "utf8");
  // Each cue is a timing line, then its text, up to a blank line.
  const lines = vtt.split("\n\n").slice(1).map((cue) => cue.split("\n").slice(1).join("\n").trim());
  assert.ok(lines.length > 10);
  const labelled = lines.map(splitCue).filter((line) => line.label);
  assert.ok(labelled.length > lines.length / 2, "most lines lead with their scene's label");
  for (const { label, sentence } of lines.map(splitCue)) {
    assert.doesNotMatch(sentence, /<\/?c/, `a tag is left in: ${sentence}`);
    assert.ok(sentence.length > 0);
    if (label) assert.doesNotMatch(label, /[<>]/);
  }
});
