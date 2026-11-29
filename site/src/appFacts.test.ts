import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { SUPPORT_LINKS } from "../../apps/desktop/src/app/supportLinks.ts";
import { LATER } from "../../apps/desktop/src/routes/catalog/later.ts";
import { donate } from "./links.ts";
import { listOf, pluginFacts, pluginUses, providerNames, providerRows, roadmapSections } from "./appFacts.ts";

const root = join(import.meta.dirname, "..", "..");
const read = (path: string) => readFileSync(join(root, path), "utf8");
const pages = join(root, "site", "src", "pages");
// The site's pages, and the README, which says the same things (D-APP-143).
const pageText = () => [
  ...readdirSync(pages, { recursive: true })
    .filter((f) => /\.(astro|md)$/.test(String(f)))
    .map((f) => [String(f), readFileSync(join(pages, String(f)), "utf8")] as const),
  ["README.md", read("README.md")] as const,
];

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
test("no page, nor the README, names a provider or a Coming later idea by hand", () => {
  const names = [...providerNames(read("plugins/uplink/data/providers.toml")), ...LATER.map((idea) => idea.name)];
  for (const [file, text] of pageText()) {
    const fix = file === "README.md" ? "link the site's page that lists it" : "take it from appData.ts";
    for (const name of names) assert.ok(!text.includes(name), `${file} names ${name} by hand; ${fix}`);
  }
});

test("a plugin's lines and the providers' facts are read whole from the app's files", () => {
  const uses = pluginUses(read("plugins/uplink/manifest.toml"));
  assert.ok(uses.keeps.length >= 3 && uses.keeps.every((line) => line.endsWith(".")));
  assert.ok(uses.connects.some((line) => line.includes("telling your contacts")));
  assert.ok(uses.assistant.length >= 3);
  assert.deepEqual(pluginUses(read("plugins/downlink/manifest.toml")).takes.length, 1);
  const rows = providerRows(read("plugins/uplink/data/providers.toml"));
  assert.equal(rows.length, providerNames(read("plugins/uplink/data/providers.toml")).length);
  for (const row of rows) assert.ok(row.privacy && row.price && row.domain && row.encryption && row.storage, row.name);
  assert.ok(rows.some((row) => row.copy === "A file you import") && rows.some((row) => row.copy === "Copied by Freeorbit"));
});

// D-APP-136: the roadmap's five lists are what the site shows, and its Ideas
// are the catalog's Coming later, word for word.
test("the roadmap has its five lists, and its ideas are the catalog's Coming later", () => {
  const sections = roadmapSections(read("docs/app/roadmap.md"));
  assert.deepEqual(sections.map((section) => section.title), ["Done", "Now", "Next", "Later", "Ideas"]);
  for (const section of sections) assert.ok(section.items.length > 0, `${section.title} is empty`);
  const ideas = sections.find((section) => section.title === "Ideas")?.items ?? [];
  assert.deepEqual(ideas.map((idea) => idea.lead.replace(/\.$/, "")), LATER.map((idea) => idea.name));
  assert.deepEqual(ideas.map((idea) => idea.rest), LATER.map((idea) => idea.about));
});

// MOD-384: the README's answers are the site's FAQ, word for word, so a change
// to one shows up as a failure until the other follows. A sentence that only
// links on, such as to the Uplink page, is the README's own.
test("each sentence of the README's answers is in the site's FAQ", () => {
  const readme = read("README.md");
  const questions = readme.slice(readme.indexOf("## Questions"), readme.indexOf("## Build from source"));
  const answers = [...questions.matchAll(/<\/summary>([\s\S]*?)<\/details>/g)].map((m) => m[1] ?? "");
  assert.ok(answers.length >= 5, "the README has its answers");
  const index = read("site/src/pages/index.astro");
  const faq = index
    .slice(index.indexOf('id="faq"'), index.indexOf("</section>", index.indexOf('id="faq"')))
    // The site names the providers from appData.ts where the README says "the providers".
    .replace("{providerList}", "the providers")
    .replace(/<[^>]+>/g, " ")
    .replace(/\s+/g, " ");
  for (const answer of answers) {
    for (const sentence of answer.replace(/\s+/g, " ").trim().split(/(?<=\.) /)) {
      if (sentence.includes("](")) continue;
      assert.ok(faq.includes(sentence), `README.md's answer "${sentence}" is not in the site's FAQ`);
    }
  }
});

// APP-47.8: the app's Support group gives to the same places as the site and README.
test("the app's support links are the site's and the README's", () => {
  const app = SUPPORT_LINKS.map((link) => [link.name, link.href]);
  assert.deepEqual(app, donate.map((link) => [link.name, link.href]));
  const readme = read("README.md");
  const section = readme.slice(readme.indexOf("## Support development"), readme.indexOf("## Contributing"));
  const listed = [...section.matchAll(/^- \[([^\]]+)\]\(([^)]+)\)$/gm)].map((m) => [m[1], m[2]]);
  assert.deepEqual(listed, app);
});
