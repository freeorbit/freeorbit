import { formatBytes, percent } from "@dealphabet/plugin-client/format";
import type {
  Finish,
  FoundService,
  JobSnapshot,
  PrepareStatus,
  ReadPhase,
  TakeoutSummary,
} from "@dealphabet/plugin-client";
import type { StatusState } from "@dealphabet/ui-kit";
import { counted } from "@dealphabet/ui-kit/format";

/** A file's size, and how many parts it came in. */
export function fileSizeLabel(bytes: number, parts: number): string {
  const size = formatBytes(bytes);
  if (parts > 1) return `${parts} parts, ${size}`;
  return size;
}

/** A job's progress line. */
export function jobMeta(job: JobSnapshot): string {
  if (job.state === "paused") return "Paused";
  return percent(job.done, job.total);
}

/** What the read step says for this phase. */
export function bringNote(phase: ReadPhase | undefined): string {
  switch (phase) {
    case "noted":
      return "Chosen. Not read yet.";
    case "running":
      return "Reading…";
    case "paused":
      return "Paused";
    case "failed":
      return "Could not read";
    case "ready":
      return "Done. Read-only.";
    default:
      return "Not yet";
  }
}

/** What the size step says about the archive and the new mailbox. */
export function sizeNote(
  summary: TakeoutSummary | null | undefined,
  phase: ReadPhase | undefined,
  live = false,
): string {
  if (summary) {
    return `${counted(summary.messages, "message", "messages")}${live ? ", live" : ""}. About ${counted(summary.serviceEstimate, "service", "services")}, an estimate.${live ? "" : " A snapshot."}`;
  }
  if (phase === "running" || phase === "paused") return "Reading…";
  return "Not yet";
}

/** The Prepare overview's line about the archive. */
export function archiveLine(status: PrepareStatus): string {
  const name = status.fileName ?? "Takeout archive";
  const size = fileSizeLabel(status.fileBytes, status.fileParts);
  return `Read-only. ${name}, ${size}. The file is unchanged.`;
}

const MISSING: Record<string, string> = {
  mail: "No mail was in this archive.",
  contacts: "No contacts were in this archive.",
  calendars: "No calendars were in this archive.",
};

/** The words for one part missing from the archive. */
export function missingLine(key: string): string {
  return MISSING[key] ?? `${key} was not in this archive.`;
}

// Lines about a found service, for the scan list, the checklist, and the open service.

/** A row's first and last year, or the one year. */
function years(row: FoundService): string {
  const start = row.earliest?.slice(0, 4);
  const end = row.latest?.slice(0, 4);
  if (!start && !end) return "";
  if (!start || !end || start === end) return start || end || "";
  return `${start}–${end}`;
}

/** Messages, years, and kinds, as one line. */
export function subtitle(row: FoundService): string {
  const bits = [counted(row.count, "message", "messages")];
  const span = years(row);
  if (span) bits.push(span);
  if (row.kinds.length > 0) bits.push(row.kinds.join(", "));
  return bits.join(" · ");
}

const WROTE = "you wrote to them";

/** A list in words: "a, b and c". */
function joinAnd(words: string[]): string {
  if (words.length <= 1) return words.join("");
  return `${words.slice(0, -1).join(", ")} and ${words[words.length - 1]}`;
}

/** The text with its first letter in capitals. */
function capitalize(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** The checklist row's one line: the kinds in words. Counts and years belong to the open service. */
function kindsLine(row: FoundService): string {
  const words = row.kinds.filter((kind) => kind !== WROTE);
  const sentences: string[] = [];
  if (words.length > 0) sentences.push(`${capitalize(joinAnd(words))} mail.`);
  if (row.kinds.includes(WROTE)) sentences.push("You wrote to them.");
  if (sentences.length === 0) return counted(row.count, "message", "messages");
  return sentences.join(" ");
}

/** The row's line: the kinds, then which guide it has. */
export function rowLine(row: FoundService): string {
  const kinds = kindsLine(row);
  if (row.guide === "yours") return `${kinds} Your own guide.`;
  if (row.guide === "none") return `${kinds} No guide yet.`;
  return kinds;
}

/** Handled services over the whole list. The frame puts this on the Checklist tab. */
export function checklistLabel(rows: FoundService[]): string {
  if (rows.length === 0) return "";
  const todo = rows.filter((row) => row.status === "todo").length;
  return ` ${rows.length - todo} of ${rows.length}`;
}

/** Where the watch stands: waiting on the user when there is something to review. */
export function watchState(finish: Finish): StatusState {
  if (finish.watch.pending.length > 0 || finish.watch.mode === "takeout") return "waiting";
  return finish.watch.stopped ? "skipped" : "progress";
}

const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/** `2026-11-02` as "2 November". */
export function dayLabel(day: string): string {
  const [, month, date] = day.split("-").map(Number);
  if (!month || !date) return day;
  return `${date} ${MONTHS[month - 1]}`;
}

/** A typed server as host and port. "host:port" keeps the port, else IMAP over TLS on 993, or GreenMail's 3143 on loopback. */
export function splitServer(text: string): { host: string; port: number } {
  const trimmed = text.trim();
  const match = /^(.*?):(\d{1,5})$/.exec(trimmed);
  if (match?.[1] && match[2] && !match[1].includes(":")) return { host: match[1], port: Number(match[2]) };
  const loopback = trimmed === "localhost" || trimmed === "127.0.0.1";
  return { host: trimmed, port: loopback ? 3143 : 993 };
}
