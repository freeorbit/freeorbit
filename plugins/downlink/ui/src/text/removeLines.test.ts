import assert from "node:assert/strict";
import { test } from "node:test";

import { removeLines } from "./removeLines.ts";

const base = { company: "Orbit Mobile", companyGoes: true, requests: 1, sent: 1, checkOn: null };

test("a company's only request says what goes, as dr-confirm-remove does (DR-17)", () => {
  const lines = removeLines({ ...base, checkOn: "2027-01-12" });
  assert.equal(lines.title, "Remove Orbit Mobile?");
  assert.equal(
    lines.body,
    "Orbit Mobile comes off your list with its one request. The letter as sent, its dates, your details for it, your notes, and the check on 12 Jan are deleted from Freeorbit. Backups made before today still hold them.",
  );
  assert.equal(lines.note, "A letter you already sent is not unsent, and this does not contact Orbit Mobile. To keep a record, export it first.");
  assert.equal(lines.canExport, true);
});

test("a request with others beside it leaves the company on the list (DR-17)", () => {
  // C-DR-157
  const lines = removeLines({ ...base, companyGoes: false, sent: 0 });
  assert.equal(lines.title, "Remove this request to Orbit Mobile?");
  assert.match(lines.body, /The letter, its dates, your notes are deleted/);
  assert.match(lines.body, /Orbit Mobile stays on your list/);
  assert.equal(lines.note, "This does not contact Orbit Mobile. To keep a record, export it first.");
});

test("several requests are counted, and none offers no export (DR-04, DR-17)", () => {
  // C-DR-127
  assert.match(removeLines({ ...base, requests: 3, sent: 2 }).body, /with its 3 requests\. Their letters, dates/);
  const none = removeLines({ ...base, requests: 0, sent: 0 });
  assert.equal(none.canExport, false);
  assert.equal(none.note, "This does not contact Orbit Mobile.");
});
