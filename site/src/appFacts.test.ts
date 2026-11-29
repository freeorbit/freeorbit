import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { LATER } from "../../apps/desktop/src/routes/catalog/later.ts";
import { listOf, pluginFacts, providerNames } from "./appFacts.ts";

const root = join(import.meta.dirname, "..", "..");
const read = (path: string) => readFileSync(join(root, path), "utf8");
const pages = join(root, "site", "src", "pages");
const pageText = () =>
  readdirSync(pages, { recursive: true })
    .filter((f) => String(f).endsWith(".astro"))
    .map((f) => [String(f), readFileSync(join(pages, String(f)), "utf8")] as const);

test("each plugin's name and summary come from its manifest", () => {
  const uplink = pluginFacts(read("plugins/uplink/manifest.toml"));
  assert.equal(uplink.name, "Uplink");
  assert.match(uplink.sentences[0] ?? "", /^Move your email/);
  assert.equal(pluginFacts(read("plugins/downlink/manifest.toml")).name, "Downlink");
});

test("Uplink's providers are read from providers.toml, every one", () => {
  const text = read("plugins/uplink/data/providers.toml");
  const names = providerNames(text);
  assert.equal(names.length, (text.match(/^\[\[provider\]\]$/gm) ?? []).length);
  assert.ok(names.includes("Fastmail"));
  assert.equal(listOf(["A", "B", "C"]), "A, B, and C");
});

// D-APP-132: a page that names a provider or a Coming later idea by hand can
// go stale; it takes them from appData.ts instead.
test("no page names a provider or a Coming later idea by hand", () => {
  const names = [...providerNames(read("plugins/uplink/data/providers.toml")), ...LATER.map((idea) => idea.name)];
  for (const [file, text] of pageText()) {
    for (const name of names) assert.ok(!text.includes(name), `${file} names ${name} by hand; take it from appData.ts`);
  }
});
