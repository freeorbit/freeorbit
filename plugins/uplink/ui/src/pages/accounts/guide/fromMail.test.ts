import assert from "node:assert/strict";
import { test } from "node:test";

import { fromMailView, linkParts } from "./fromMail.ts";

test("a web link's host stands apart from its path", () => {
  assert.deepEqual(linkParts("https://harbor-weekly.test/unsubscribe?u=1"), {
    web: true,
    before: "https://",
    host: "harbor-weekly.test",
    after: "/unsubscribe?u=1",
  });
  assert.equal(linkParts("https://list.test").after, "");
});

test("a mailto is a draft, and its domain stands apart", () => {
  assert.deepEqual(linkParts("mailto:leave@list-only.test?subject=stop"), {
    web: false,
    before: "mailto:leave@",
    host: "list-only.test",
    after: "?subject=stop",
  });
});

test("with no guide the tab offers Write my own; with one, the guide shows under the link", () => {
  // C-GM-252
  assert.deepEqual(fromMailView({ ours: "none" }), { offerWrite: true, showGuide: false });
  assert.deepEqual(fromMailView({ ours: "not-covered" }), { offerWrite: true, showGuide: false });
  assert.deepEqual(fromMailView({ ours: "covered" }), { offerWrite: false, showGuide: true });
  assert.deepEqual(fromMailView({ ours: "none", own: { kind: "note" } }), { offerWrite: false, showGuide: true });
});
