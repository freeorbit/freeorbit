import assert from "node:assert/strict";
import { test } from "node:test";

import { buttonAddress, webAddress } from "./webAddress.ts";

test("a bare address gets https, as the backend does", () => {
  assert.equal(webAddress(" help.example.test/email "), "https://help.example.test/email");
  assert.equal(webAddress("example.test:443/a"), "https://example.test:443/a");
});

test("a web address stays as typed", () => {
  assert.equal(webAddress("HTTPS://help.example.test"), "HTTPS://help.example.test");
});

test("any other scheme is refused", () => {
  for (const typed of ["mailto:help@example.test", "javascript:void(0)", "ftp://example.test/a"]) {
    assert.equal(webAddress(typed), null, typed);
  }
});

test("a button takes a mailto address as typed, as the backend does", () => {
  // APP-24.10, D-APP-058.
  assert.equal(buttonAddress(" mailto:help@example.test "), "mailto:help@example.test");
  assert.equal(buttonAddress("help.example.test"), "https://help.example.test");
  for (const typed of ["mailto:", "mailto:?subject=x", "javascript:void(0)"]) {
    assert.equal(buttonAddress(typed), null, typed);
  }
});
