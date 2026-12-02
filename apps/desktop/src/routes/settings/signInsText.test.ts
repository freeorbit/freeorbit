import assert from "node:assert/strict";
import { test } from "node:test";

import { removeTitle, savedCount, signInLine, signInsNote } from "./signInsText.ts";

const claude = { id: "freeorbit/claude_api_key", owner: "Assistant", label: "the Claude key" };
const locked = "The system keychain is off, locked, or has no keyring to save into.";

test("APP-49.1: the row says how many are saved, or none", () => {
  assert.equal(savedCount(3), "3 in this computer's keychain");
  assert.equal(savedCount(0), "None saved");
  assert.equal(signInsNote(0, null), "Freeorbit has nothing in this computer's keychain.");
  assert.equal(signInsNote(3, null), "Remove them before you uninstall Freeorbit. Your data and settings stay.");
});

test("APP-49.2: each sign-in by name, and a title that counts them", () => {
  assert.equal(signInLine({ id: "uplink/gmail-imap-password", owner: "Uplink", label: "the Gmail app password" }), "Uplink: the Gmail app password");
  assert.equal(removeTitle(1), "Remove 1 sign-in?");
  assert.equal(removeTitle(3), "Remove 3 sign-ins?");
});

test("APP-49.5: one the keychain kept is named with why, and the others counted", () => {
  const last = { removed: 2, kept: [{ signIn: claude, reason: locked }] };
  assert.equal(signInsNote(1, last), `The Claude key was not removed. ${locked} The other 2 were removed.`);
  const two = { removed: 0, kept: [{ signIn: claude, reason: locked }, { signIn: claude, reason: locked }] };
  assert.equal(signInsNote(2, two), `2 sign-ins were not removed. ${locked}`);
});
