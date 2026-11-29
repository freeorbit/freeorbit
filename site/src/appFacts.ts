// What the site says about the app, read from the app's own files so it cannot
// drift (D-APP-132): each plugin's name and summary from its manifest, and
// Uplink's providers. Pure functions on the files' text, so a test reads the
// same files with fs; appData.ts hands Astro the text.

export interface PluginFacts {
  id: string;
  name: string;
  /** The manifest's summary, sentence by sentence; the first is the tagline. */
  sentences: string[];
}

/** A top-level `key = "value"` line from a TOML file, before any table. */
export function tomlTopString(text: string, key: string): string {
  const top = text.split(/^\[/m)[0] ?? "";
  const found = new RegExp(`^${key} = "(.*)"$`, "m").exec(top);
  if (!found?.[1]) throw new Error(`no top-level ${key} in the manifest`);
  return found[1];
}

/** A plugin's name and summary from its manifest.toml. */
export function pluginFacts(manifest: string): PluginFacts {
  const summary = tomlTopString(manifest, "summary");
  return {
    id: tomlTopString(manifest, "id"),
    name: tomlTopString(manifest, "name"),
    sentences: summary.split(/(?<=\.)\s+/).filter(Boolean),
  };
}

/** Each provider's name from providers.toml, in the file's order. */
export function providerNames(providers: string): string[] {
  return providers
    .split(/^\[\[provider\]\]$/m)
    .slice(1)
    .map((block) => /^name = "(.*)"$/m.exec(block)?.[1])
    .filter((name): name is string => Boolean(name));
}

/** Names joined as a sentence: "A, B, and C". */
export function listOf(names: readonly string[]): string {
  if (names.length <= 2) return names.join(" and ");
  return `${names.slice(0, -1).join(", ")}, and ${names[names.length - 1]}`;
}

/** A top-level `key = [ "…", … ]` list of strings from a TOML file. */
export function tomlTopList(text: string, key: string): string[] {
  const top = text.split(/^\[\[/m)[0] ?? "";
  const found = new RegExp(`^${key} = \\[([\\s\\S]*?)^\\]`, "m").exec(top);
  if (!found?.[1]) return [];
  return [...found[1].matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((m) => (m[1] ?? "").replace(/\\"/g, '"'));
}

/** Each `[[table]]` block's `key = "value"` lines, in the file's order. */
export function tomlTables(text: string, table: string): Record<string, string>[] {
  return text
    .split(new RegExp(`^\\[\\[${table}\\]\\]$`, "m"))
    .slice(1)
    .map((block) => block.split(/^\[/m)[0] ?? "")
    .map((block) => Object.fromEntries([...block.matchAll(/^(\w+) = "((?:[^"\\]|\\.)*)"$/gm)].map((m) => [m[1], (m[2] ?? "").replace(/\\"/g, '"')])));
}

/** What a plugin's catalog page lists: what it keeps, what it uses, where it connects, and what the assistant can do in it. */
export function pluginUses(manifest: string) {
  return {
    keeps: tomlTopList(manifest, "storage"),
    uses: tomlTables(manifest, "accounts").map((row) => row.label ?? ""),
    connects: tomlTables(manifest, "hosts").map((row) => row.reason ?? ""),
    takes: tomlTables(manifest, "takes").map((row) => row.label ?? ""),
    assistant: tomlTables(manifest, "ai_actions").map((row) => row.label ?? ""),
  };
}

/** Uplink's providers, each with the five facts the app shows (GM-03). */
export function providerRows(providers: string) {
  return tomlTables(providers, "provider").map((row) => ({
    name: row.name ?? "",
    privacy: row.privacy ?? "",
    price: row.price ?? "",
    domain: row.domain ?? "",
    encryption: row.encryption ?? "",
    storage: row.storage ?? "",
    copy: row.mail_copy === "imap" ? "Copied by Freeorbit" : "A file you import",
  }));
}

export interface RoadmapItem {
  /** The bold lead, such as "Leave Gmail.", or empty when a line has none. */
  lead: string;
  rest: string;
}

/** The roadmap's public lists from docs/app/roadmap.md (D-APP-136): each `## ` section before Sources, and its `- ` lines. */
export function roadmapSections(text: string): { title: string; items: RoadmapItem[] }[] {
  const sections: { title: string; items: RoadmapItem[] }[] = [];
  for (const part of text.split(/^## /m).slice(1)) {
    const [heading = "", ...lines] = part.split("\n");
    if (heading.trim() === "Sources") break;
    const items = lines
      .filter((line) => line.startsWith("- "))
      .map((line) => {
        const found = /^- \*\*(.+?)\*\*\s*(.*)$/.exec(line);
        return found ? { lead: found[1] ?? "", rest: found[2] ?? "" } : { lead: "", rest: line.slice(2) };
      });
    sections.push({ title: heading.trim(), items });
  }
  return sections;
}
