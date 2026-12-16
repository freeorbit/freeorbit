import assert from "node:assert/strict";
import { test } from "node:test";

import type { CrosslinkPrepare, CrosslinkProduct, CrosslinkSource } from "@freeorbit/plugin-client";

import { codesReason, prepareAction, prepareStepViews, snapshotLine, sourcesLine, stateTag } from "./lines.ts";

const source = (id: number, product: string, name: string): CrosslinkSource => ({
  id,
  kind: "browser",
  product,
  name,
  addedOn: "2026-12-16",
  steps: [],
});

const product = (id: string, holdsCodes: boolean): CrosslinkProduct => ({ id, name: id, kind: "browser", holdsCodes, macOnly: false });

const prepare = (over: Partial<CrosslinkPrepare> & { setUpOn?: string | null } = {}): CrosslinkPrepare =>
  ({
    state: "in-progress",
    choice: { managerId: null, ownManagerName: null, setUpOn: over.setUpOn ?? null, codesTo: null },
    managerName: null,
    needsCodes: false,
    codesName: null,
    managerHoldsCodes: false,
    next: "sources",
    ...over,
  }) as CrosslinkPrepare;

test("sources are counted in words", () => {
  assert.equal(sourcesLine(1), "1 source");
  assert.equal(sourcesLine(5), "5 sources");
});

test("each state has one tag, on both pages", () => {
  assert.deepEqual(stateTag("done"), { text: "Done", state: "done" });
  assert.deepEqual(stateTag("in-progress"), { text: "In progress", state: "progress" });
  assert.deepEqual(stateTag("not-started"), { text: "Not started", state: "none" });
});

test("Prepare's steps stand as the picks say", () => {
  const cases: [string, CrosslinkPrepare, number, string][] = [
    ["nothing yet", prepare(), 0, "sources:-:ready manager:-:wait setup:-:wait"],
    ["sources ticked", prepare(), 2, "sources:2 sources:ready manager:-:ready setup:-:wait"],
    ["manager picked", prepare({ managerName: "Bitwarden" }), 2, "sources:2 sources:ready manager:Bitwarden:ready setup:-:ready"],
    [
      "set up, codes needed",
      prepare({ managerName: "Bitwarden", setUpOn: "2026-12-16", needsCodes: true, codesName: "Ente Auth" }),
      1,
      "sources:1 source:ready manager:Bitwarden:ready setup:Done 16 Dec 2026:ready codes:Ente Auth:ready",
    ],
    [
      "codes wait on the set-up",
      prepare({ managerName: "Bitwarden", needsCodes: true }),
      1,
      "sources:1 source:ready manager:Bitwarden:ready setup:-:ready codes:-:wait",
    ],
  ];
  for (const [name, view, count, want] of cases) {
    const got = prepareStepViews(view, count)
      .map((s) => `${s.id}:${s.done ?? "-"}:${s.ready ? "ready" : "wait"}`)
      .join(" ");
    assert.equal(got, want, name);
  }
});

test("Where codes go names the first source that holds codes", () => {
  const products = [product("chrome", false), product("authy", true)];
  assert.equal(codesReason([source(1, "chrome", "Chrome")], products), null);
  assert.equal(codesReason([source(1, "chrome", "Chrome"), source(2, "authy", "Authy")], products), "Needed because Authy is one of your sources.");
});

test("the snapshot line gives the oldest check and each row's first source", () => {
  const rows = [
    { checked: "2026-12-16", sources: [{ label: "Bitwarden pricing" }, { label: "Downloads" }] },
    { checked: "2026-11-02", sources: [{ label: "KeePassXC docs" }] },
  ];
  assert.equal(snapshotLine("manager list", rows), "From our manager list, checked 2 Nov 2026: Bitwarden pricing, KeePassXC docs.");
});

test("the suggested Prepare action names its step", () => {
  assert.equal(prepareAction(prepare({ next: "sources" })), "Say where your sign-ins are");
  assert.equal(prepareAction(prepare({ next: "setup", managerName: "Bitwarden" })), "Set up Bitwarden");
  assert.equal(prepareAction(prepare({ next: "codes" })), "Choose where codes go");
});
