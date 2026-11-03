import assert from "node:assert/strict";
import { test } from "node:test";

import { findingRows, frontmatter, openQuestions, repeatedHeadings, section, tokens, wholeReads } from "./doc-facts.mjs";

test("a section ends at the next heading at its level or above", () => {
  const text = "## A\none\n### B\ntwo\n## C\nthree\n";
  assert.equal(section(text, "## A"), "one\n### B\ntwo");
  assert.equal(section(text, "### B"), "two");
  assert.equal(section(text, "## Missing"), "");
});

test("open questions are counted per heading, and an empty heading is left out", () => {
  const text = "## Open questions\n\nIntro.\n\n### Chunk 7\n\n- **One.** a\n  - nested\n- **Two.** b\n\n### Chunk 8\n\nNone.\n\n## Resolved\n\n- old\n";
  assert.deepEqual(openQuestions(text), [{ heading: "Chunk 7", count: 2 }]);
});

test("finding rows are the linked rows of a table", () => {
  assert.deepEqual(findingRows("| ID | Status |\n| --- | --- |\n| [A-001](#a-001) | open |\n"), ["| [A-001](#a-001) | open |"]);
});

test("a heading repeated at one level is found, and one in code is not", () => {
  assert.deepEqual(repeatedHeadings("## A\n## B\n### A\n## A\n```\n## B\n```\n"), ["## A"]);
});

test("a sentence that reads a large doc with no search is found", () => {
  const large = ["docs/log/decisions.md"];
  const text = "Read `docs/log/decisions.md` first. Search decisions.md for a topic. This is read-only decisions.md.";
  assert.deepEqual(
    wholeReads(text, large).map((hit) => hit.line),
    ["Read `docs/log/decisions.md` first."],
  );
});

test("frontmatter and tokens", () => {
  assert.equal(frontmatter("---\nname: a\n---\nbody"), "name: a");
  assert.equal(frontmatter("no frontmatter"), "");
  assert.equal(tokens(4000), 1000);
});
