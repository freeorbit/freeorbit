import type { HandoverApproved, HandoverItem, HandoverOffer } from "@freeorbit/plugin-client";
import { joinAnd, counted } from "@freeorbit/ui-kit/format";

/** An item's name, the first value of its `name` field. */
export function itemName(item: HandoverItem): string {
  return item.fields.name?.[0] ?? item.key;
}

/** An item's detail line: every other field that goes, then the sender's note (APP-37). */
export function itemDetail(item: HandoverItem, fields: string[]): string {
  const parts = fields
    .filter((field) => field !== "name")
    .map((field) => {
      const values = item.fields[field] ?? [];
      return values.length ? values.join(", ") : `No ${field.replace(/s$/, "")}`;
    });
  if (item.note) parts.push(item.note);
  return parts.join(" · ");
}

/** "Name and domains only", from the fields that go. */
export function fieldsLine(fields: string[]): string {
  const words = fields.map((field) => field.replace(/-/g, " "));
  const joined = joinAnd(words);
  return `${joined.charAt(0).toUpperCase()}${joined.slice(1)} only`;
}

/** "Send 11 services", or "Send 1 service". */
export function sendLabel(count: number, kind: string): string {
  const one = kind.replace(/s$/, "");
  return `Send ${counted(count, one, kind)}`;
}

/** The keys that start ticked, as a set: a tick is one lookup (MOD-221). */
export function startTicked(offer: HandoverOffer): Set<string> {
  return new Set(offer.items.filter((item) => item.ticked).map((item) => item.key));
}

/** The ticked keys with `key` flipped, as a new set. */
export function toggled(ticked: ReadonlySet<string>, key: string): Set<string> {
  const next = new Set(ticked);
  if (!next.delete(key)) next.add(key);
  return next;
}

/** The ticked items with the fields shown for them, so core can refuse a list that changed (SEC-049). */
export function approvedItems(offer: HandoverOffer, ticked: ReadonlySet<string>): HandoverApproved[] {
  return offer.items
    .filter((item) => ticked.has(item.key))
    .map((item) => ({ key: item.key, fields: item.fields }));
}
