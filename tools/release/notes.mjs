// A release's notes: its section of CHANGELOG.md. A final version needs a
// section of its own. A pre-release uses its own section if there is one, and
// otherwise the Unreleased section, since its notes become the final's later.

/** The body under `## <name>`, where the heading may carry a date after a space. Null when missing. */
export function changelogSection(text, name) {
  const lines = text.split("\n");
  const start = lines.findIndex((line) => line === `## ${name}` || line.startsWith(`## ${name} `));
  if (start < 0) return null;
  const end = lines.findIndex((line, i) => i > start && line.startsWith("## "));
  return lines.slice(start + 1, end < 0 ? undefined : end).join("\n").trim();
}

/** The notes for a version, or throws a sentence saying which section to write. */
export function releaseNotes(changelog, version) {
  const preRelease = version.includes("-");
  const notes = changelogSection(changelog, version) ?? (preRelease ? changelogSection(changelog, "Unreleased") : null);
  if (!notes) {
    const wanted = preRelease ? `## ${version} or ## Unreleased` : `## ${version}`;
    throw new Error(`CHANGELOG.md has no notes for ${version}. Write them under ${wanted}.`);
  }
  return notes;
}
