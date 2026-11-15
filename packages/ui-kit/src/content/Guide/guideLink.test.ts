import assert from "node:assert/strict";
import { test } from "node:test";

import { guideLinkOpens } from "./guideLink.ts";

// APP-24.10, R-APP-33, D-APP-058: https or mailto open; anything else is plain text.
test("a guide link opens only for https and mailto", () => {
  assert.equal(guideLinkOpens("https://help.example.test/email"), true);
  assert.equal(guideLinkOpens("mailto:help@example.test"), true);
  assert.equal(guideLinkOpens("MAILTO:help@example.test?subject=Email"), true);
  for (const address of [
    "http://help.example.test/email",
    "javascript:alert(1)",
    "file:///etc/passwd",
    "https://",
    "mailto:",
    "https://help.example.test/a b",
    "ftp://help.example.test",
    "help.example.test",
  ]) {
    assert.equal(guideLinkOpens(address), false, address);
  }
});
