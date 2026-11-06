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

// The notes template (decided 2026-11-06): a summary of a sentence or two, then
// these headings in this order, each left out when it would be empty. The
// headings are `###`, since `##` ends a changelog section.
export const NOTE_HEADINGS = ["Before you update", "New", "Changed", "Fixed", "Known issues"];
const CHANGE_HEADINGS = ["New", "Changed", "Fixed"];
// Internal IDs such as APP-35 or E2E-022, and chunk names, mean nothing to a user.
const INTERNAL_ID = /\b[A-Z][A-Z0-9]{1,4}-\d{2,}\b|\bchunk \d+[a-z]?\b/;

/** Each way a changelog section breaks the notes template, as a sentence. Empty when it follows it. */
export function notesProblems(section) {
  const problems = [];
  const counts = new Map();
  let heading = null;
  let summary = false;
  for (const line of section.split("\n")) {
    if (line.trim() === "") continue;
    if (INTERNAL_ID.test(line)) problems.push(`Write for users, without internal IDs: "${line.trim()}".`);
    if (/^#{1,6} /.test(line)) {
      const name = line.slice(4);
      const at = NOTE_HEADINGS.indexOf(name);
      if (!line.startsWith("### ") || at < 0) problems.push(`"${line}" is not a notes heading. Use ### with one of: ${NOTE_HEADINGS.join(", ")}.`);
      else if (heading !== null && at <= NOTE_HEADINGS.indexOf(heading)) problems.push(`"${line}" is out of order or repeated. The order is ${NOTE_HEADINGS.join(", ")}.`);
      else {
        heading = name;
        counts.set(name, 0);
      }
    } else if (heading === null) {
      if (line.startsWith("- ")) problems.push(`"${line.trim()}" comes before any heading. Start with a summary, and put entries under a heading.`);
      else summary = true;
    } else if (line.startsWith("- ")) counts.set(heading, counts.get(heading) + 1);
    else if (!line.startsWith("  ")) problems.push(`Under ### ${heading}, "${line.trim()}" is not an entry. Start an entry with "- ".`);
  }
  if (!summary) problems.push("The notes start with no summary. Write a sentence or two on what this release is about.");
  for (const [name, count] of counts) if (count === 0) problems.push(`### ${name} has no entries. Leave the heading out.`);
  if (!CHANGE_HEADINGS.some((name) => counts.get(name) > 0)) problems.push(`The notes have no entry under ${CHANGE_HEADINGS.join(", ")}.`);
  return problems;
}

/** The line a pre-release's notes start with, on its release page only. */
export function preReleaseBanner(version) {
  return `> Pre-release for testing. Install it by hand. It may change before ${version.split("-")[0]}.`;
}
