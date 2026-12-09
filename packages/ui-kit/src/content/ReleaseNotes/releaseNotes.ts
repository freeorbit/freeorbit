/** One block of release notes: a paragraph, a heading, or a list. */
export type NotesBlock =
  | { kind: "paragraph"; text: string }
  | { kind: "heading"; text: string }
  | { kind: "list"; items: string[] };

/** One run of text, bold or not. */
export interface NotesSpan {
  text: string;
  bold: boolean;
}

/**
 * Reads release notes as the changelog's template writes them (CH-91): a
 * summary, `### ` headings, `- ` entries whose next lines start with two
 * spaces, and `**bold**`. A line it does not know is kept as plain text, never
 * as markup.
 */
export function readReleaseNotes(notes: string): NotesBlock[] {
  const blocks: NotesBlock[] = [];
  // What the next line can add to: a paragraph, the last entry, or nothing.
  let open: "paragraph" | "item" | null = null;
  for (const raw of notes.replace(/\r\n?/g, "\n").split("\n")) {
    const line = raw.trimEnd();
    const last = blocks[blocks.length - 1];
    if (line.trim() === "") {
      open = null;
      continue;
    }
    const heading = /^#{1,6} +(.*)$/.exec(line);
    if (heading) {
      blocks.push({ kind: "heading", text: (heading[1] ?? "").trim() });
      open = null;
    } else if (/^[-*] /.test(line)) {
      const item = line.slice(2).trim();
      if (last?.kind === "list") last.items.push(item);
      else blocks.push({ kind: "list", items: [item] });
      open = "item";
    } else if (open === "item" && last?.kind === "list" && /^\s/.test(line)) {
      last.items.push(`${last.items.pop() ?? ""} ${line.trim()}`);
    } else {
      const text = line.replace(/^> ?/, "").trim();
      if (open === "paragraph" && last?.kind === "paragraph") last.text += ` ${text}`;
      else blocks.push({ kind: "paragraph", text });
      open = "paragraph";
    }
  }
  return blocks;
}

/** Splits `**bold**` out of a line. An unmatched `**` stays as typed. */
export function notesSpans(text: string): NotesSpan[] {
  const spans: NotesSpan[] = [];
  let rest = text;
  for (;;) {
    const start = rest.indexOf("**");
    const end = start < 0 ? -1 : rest.indexOf("**", start + 2);
    if (end < 0) break;
    if (start > 0) spans.push({ text: rest.slice(0, start), bold: false });
    if (end > start + 2) spans.push({ text: rest.slice(start + 2, end), bold: true });
    rest = rest.slice(end + 2);
  }
  if (rest) spans.push({ text: rest, bold: false });
  return spans;
}
