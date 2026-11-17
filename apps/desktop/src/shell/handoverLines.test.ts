import assert from "node:assert/strict";
import { test } from "node:test";

import type { HandoverItem, HandoverOffer } from "@freeorbit/plugin-client";

import { approvedItems, fieldsLine, itemDetail, itemName, sendLabel, toggled } from "./handoverLines.ts";

const fields = ["name", "domains"];

test("an item shows its domains, or says it has none, then its note", () => {
  const scanned = { key: "a", fields: { name: ["Brightcart"], domains: ["brightcart.example", "mail.brightcart.example"] }, ticked: true, note: null } as HandoverItem;
  const added = { key: "b", fields: { name: ["Lumen Ferry"], domains: [] }, ticked: true, note: "you added this" } as HandoverItem;
  assert.equal(itemName(scanned), "Brightcart");
  assert.equal(itemDetail(scanned, fields), "brightcart.example, mail.brightcart.example");
  assert.equal(itemDetail(added, fields), "No domain · you added this");
});

test("the field line and the send button name what goes", () => {
  assert.equal(fieldsLine(fields), "Name and domains only");
  assert.equal(sendLabel(11, "services"), "Send 11 services");
  assert.equal(sendLabel(1, "services"), "Send 1 service");
});

test("only ticked items go back, each with the fields that were shown", () => {
  const item = (key: string) => ({ key, fields: { name: [key], domains: [`${key}.test`] }, ticked: true, note: null }) as HandoverItem;
  const offer = { items: [item("a"), item("b")], fields } as unknown as HandoverOffer;
  assert.deepEqual(approvedItems(offer, new Set(["b"])), [{ key: "b", fields: { name: ["b"], domains: ["b.test"] } }]);
});

// MOD-221: a tick flips one key in a new set.
test("a tick flips one key", () => {
  const ticked = toggled(new Set(["a"]), "b");
  assert.deepEqual([...ticked].sort(), ["a", "b"]);
  assert.deepEqual([...toggled(ticked, "a")], ["b"]);
});
