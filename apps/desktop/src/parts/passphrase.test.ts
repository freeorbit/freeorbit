import assert from "node:assert/strict";
import { test } from "node:test";

import { entriesDiffer, reconnectLines } from "./passphrase.ts";

// APP-21.5, D-APP-064: the dialog checks only that the entries match; the core counts.
test("entries that differ are refused, and NFC matches NFD", () => {
  assert.equal(entriesDiffer("APPCANARY-pass-0201", "APPCANARY-pass-0202"), "The two passphrases do not match.");
  assert.equal(entriesDiffer("\u00e9".repeat(12), "e\u0301".repeat(12)), null);
  assert.equal(entriesDiffer("short", "short"), null);
});

// APP-21.4: each key to connect again, by name.
test("the reconnect list names each plugin and the cloud service", () => {
  assert.deepEqual(reconnectLines({ plugins: ["Uplink"], cloudHost: "models.example.test" }), [
    "Sign in again in Uplink. Its password was not in the backup.",
    "Enter the API key for models.example.test again, in Settings, under Assistant.",
  ]);
  assert.deepEqual(reconnectLines({ plugins: [], cloudHost: null }), []);
});

// SEC-125: the Claude key is named as the app's own, never as a plugin.
test("the reconnect list names the Claude key in its own line", () => {
  assert.deepEqual(reconnectLines({ plugins: ["Uplink"], claude: true, cloudHost: null }), [
    "Sign in again in Uplink. Its password was not in the backup.",
    "Enter your Claude API key again, in Settings, under Assistant.",
  ]);
});
