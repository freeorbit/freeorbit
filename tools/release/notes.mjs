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

// The footer every release's notes end with (APP-27): the supported systems,
// taken from the README so the list has one source, and, until chunk 19j sets
// the update address, a line saying this version does not update itself.
export const NO_UPDATES = "This version does not update itself. Install the next version by hand, from its release page.";

/** The bullet lines under the README's `## Supported systems`, or throws. */
export function supportedSystems(readme) {
  const bullets = (changelogSection(readme, "Supported systems") ?? "").split("\n").filter((line) => line.startsWith("- "));
  if (bullets.length === 0) throw new Error("README.md lists no supported systems under ## Supported systems.");
  return bullets.join("\n");
}

/** Whether update.rs sets an update address, read from its `UPDATE_ADDRESS` constant. Throws when it is missing. */
export function updateAddressSet(source) {
  const match = source.match(/^const UPDATE_ADDRESS: Option<&str> = (None|Some\(.+\));$/m);
  if (!match) throw new Error("update.rs has no UPDATE_ADDRESS constant to read.");
  return match[1] !== "None";
}

/** The footer for the notes, from the README and update.rs texts. */
export function notesFooter(readme, updateSource) {
  const parts = ["## Supported systems", supportedSystems(readme)];
  if (!updateAddressSet(updateSource)) parts.push("## Updates", NO_UPDATES);
  return parts.join("\n\n");
}
