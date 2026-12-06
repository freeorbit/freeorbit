// How long freeorbit.org's security.txt has left before its Expires date
// (D-APP-168). The tools check fails from 30 days before, so Ken renews it
// before it lapses.

import { readFileSync } from "node:fs";

/** The file the site serves at /.well-known/security.txt. */
export const FILE = new URL("../../site/public/.well-known/security.txt", import.meta.url);

/** Days of notice the check gives before Expires. */
export const NOTICE_DAYS = 30;

/** The Expires date in a security.txt's text, or null when it has none or it does not parse. */
export function expires(text) {
  const match = /^Expires:\s*(\S+)\s*$/im.exec(text);
  if (!match) return null;
  const date = new Date(match[1]);
  return Number.isNaN(date.getTime()) ? null : date;
}

/** Whole days from `now` until `date`, negative once it has passed. */
export function daysLeft(date, now = new Date()) {
  return Math.floor((date.getTime() - now.getTime()) / 86_400_000);
}

/** The real file's Expires date. */
export function siteExpires() {
  return expires(readFileSync(FILE, "utf8"));
}
