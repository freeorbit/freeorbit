import assert from "node:assert/strict";
import { test } from "node:test";

import { openRequests, takeOpening } from "./opening.ts";

test("a button that names a row opens Requests on it, once (MOD-062)", () => {
  const page = globalThis as { window?: { location: { hash: string } } };
  page.window = { location: { hash: "" } };
  try {
    assert.equal(takeOpening(), null);
    openRequests("downlink", "request-7");
    assert.equal(page.window.location.hash, "#/plugins/downlink/requests");
    assert.equal(takeOpening(), "request-7");
    assert.equal(takeOpening(), null, "taken once");
  } finally {
    delete page.window;
  }
});
