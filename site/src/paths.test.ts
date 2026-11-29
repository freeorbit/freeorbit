import assert from "node:assert/strict";
import { test } from "node:test";

import { pagePath } from "./paths.ts";

test("each page file's address, Astro or Markdown, as the sitemap lists it (TEST-073)", () => {
  for (const [file, path] of [
    ["./index.astro", "/"],
    ["./why.astro", "/why/"],
    ["./docs/index.md", "/docs/"],
    ["./docs/uplink.md", "/docs/uplink/"],
  ]) {
    assert.equal(pagePath(file), path, file);
  }
});
