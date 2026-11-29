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
