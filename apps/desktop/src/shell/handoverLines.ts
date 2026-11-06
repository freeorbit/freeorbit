import type { HandoverApproved, HandoverItem, HandoverOffer } from "@freeorbit/plugin-client";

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
  const joined = words.length > 1 ? `${words.slice(0, -1).join(", ")} and ${words.at(-1)}` : (words[0] ?? "");
  return `${joined.charAt(0).toUpperCase()}${joined.slice(1)} only`;
}

/** "Send 11 services", or "Send 1 service". */
export function sendLabel(count: number, kind: string): string {
  const one = kind.replace(/s$/, "");
  return `Send ${count} ${count === 1 ? one : kind}`;
}

/** The keys that start ticked. */
export function startTicked(offer: HandoverOffer): string[] {
  return offer.items.filter((item) => item.ticked).map((item) => item.key);
}

/** The ticked items with the fields shown for them, so core can refuse a list that changed (SEC-049). */
export function approvedItems(offer: HandoverOffer, ticked: string[]): HandoverApproved[] {
  return offer.items
    .filter((item) => ticked.includes(item.key))
    .map((item) => ({ key: item.key, fields: item.fields }));
}
