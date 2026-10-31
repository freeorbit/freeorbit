// Reads a model's reply into the few blocks the panel draws (APP-29). It only
// splits text, so nothing in a reply can become a link, an image, or markup.
// Anything it does not know stays as words. A reply arrives a few words at a
// time, so half-written text has to read sensibly too.

export type ReplySpan = { text: string; bold: boolean };

export type ReplyBlock =
  | { kind: "paragraph"; spans: ReplySpan[] }
  | { kind: "heading"; spans: ReplySpan[] }
  | { kind: "bullets"; items: ReplySpan[][] }
  | { kind: "numbered"; items: ReplySpan[][] }
  | { kind: "table"; head: ReplySpan[][]; rows: ReplySpan[][][] };

const HEADING = /^\s{0,3}#{1,6}\s+(.*?)\s*#*\s*$/;
const BULLET = /^\s*[-*+]\s+(.*)$/;
const NUMBERED = /^\s*\d{1,3}[.)]\s+(.*)$/;
const TABLE_RULE = /^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$/;

/** Split text on `**`. A marker with no partner stays as written. */
export function replySpans(text: string): ReplySpan[] {
  const parts = text.split("**");
  const spans: ReplySpan[] = [];
  const paired = parts.length % 2 === 1 ? parts.length : parts.length - 1;
  parts.slice(0, paired).forEach((part, index) => {
    if (part) spans.push({ text: part, bold: index % 2 === 1 });
  });
  if (paired < parts.length) {
    const rest = `**${parts[parts.length - 1]}`;
    const last = spans[spans.length - 1];
    if (last && !last.bold) last.text += rest;
    else spans.push({ text: rest, bold: false });
  }
  return spans;
}

/** One table row's cells, with the outer bars left off. */
function tableCells(line: string): ReplySpan[][] {
  const row = line.trim().replace(/^\|/, "").replace(/\|$/, "");
  return row.split("|").map((cell) => replySpans(cell.trim()));
}

/** Whether this line and the next start a table. */
function startsTable(line: string, next: string | undefined): boolean {
  return line.includes("|") && next !== undefined && next.includes("-") && TABLE_RULE.test(next);
}

/** Read a reply into blocks. Every line is looked at once. */
export function replyBlocks(text: string): ReplyBlock[] {
  const lines = text.split("\n");
  const blocks: ReplyBlock[] = [];
  let paragraph: string[] = [];

  const endParagraph = () => {
    if (paragraph.length > 0) blocks.push({ kind: "paragraph", spans: replySpans(paragraph.join("\n")) });
    paragraph = [];
  };
  const addItem = (kind: "bullets" | "numbered", item: string) => {
    endParagraph();
    const last = blocks[blocks.length - 1];
    if (last?.kind === kind) last.items.push(replySpans(item));
    else blocks.push({ kind, items: [replySpans(item)] });
  };

  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index] ?? "";
    if (!line.trim()) {
      endParagraph();
      continue;
    }
    const heading = HEADING.exec(line)?.[1];
    const bullet = BULLET.exec(line)?.[1];
    const numbered = NUMBERED.exec(line)?.[1];
    if (heading !== undefined) {
      endParagraph();
      blocks.push({ kind: "heading", spans: replySpans(heading) });
    } else if (bullet !== undefined) {
      addItem("bullets", bullet);
    } else if (numbered !== undefined) {
      addItem("numbered", numbered);
    } else if (startsTable(line, lines[index + 1])) {
      endParagraph();
      const head = tableCells(line);
      const rows: ReplySpan[][][] = [];
      index += 2;
      while (lines[index]?.includes("|")) {
        rows.push(tableCells(lines[index] ?? ""));
        index += 1;
      }
      index -= 1;
      blocks.push({ kind: "table", head, rows });
    } else {
      paragraph.push(line);
    }
  }
  endParagraph();
  return blocks;
}
