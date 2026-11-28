import { formatBytes, percent } from "@freeorbit/plugin-client/format";
import type {
  Finish,
  FoundService,
  JobSnapshot,
  PrepareStatus,
  ReadPhase,
  TakeoutSummary,
} from "@freeorbit/plugin-client";
import type { StatusState } from "@freeorbit/ui-kit";
import { counted, joinAnd } from "@freeorbit/ui-kit/format";

/** A file's size, and how many parts it came in. */
export function fileSizeLabel(bytes: number, files: number): string {
  const size = formatBytes(bytes);
  if (files > 1) return `${files} files, ${size}`;
  return size;
}

const KIND_NAMES: [string, string][] = [
  ["mail", "Mail"],
  ["contacts", "Contacts"],
  ["calendars", "Calendar"],
];

/** What one chosen file holds, as its row says it (D-GM-154). Null until known: a .tgz is only known once read. */
export function kindsLabel(kinds: string[] | null | undefined): string {
  if (kinds == null) return "Known once read";
  const names = KIND_NAMES.filter(([kind]) => kinds.includes(kind)).map(([, name]) => name);
  return names.length > 0 ? names.join(", ") : "No mail, contacts, or calendars";
}

/** Names as a list: "a", "a and b", "a, b, and c". */
function listed(names: string[]): string {
  if (names.length <= 2) return names.join(" and ");
  return `${names.slice(0, -1).join(", ")}, and ${names[names.length - 1]}`;
}

/** The export's other files beside the chosen ones, offered and not added (D-GM-153). */
export function offerLine(offered: { name: string; bytes: number }[]): string {
  const [file] = offered;
  if (offered.length === 1 && file) {
    return `1 more file from this export is in this folder: ${file.name}, ${formatBytes(file.bytes)}.`;
  }
  const names = offered.length <= 3 ? `: ${listed(offered.map((file) => file.name))}` : "";
  return `${offered.length} more files from this export are in this folder${names}.`;
}

/** Parts left out of a chosen set, named before the read (D-GM-150). */
export function gapLine(gaps: string[]): string {
  const is = gaps.length === 1 ? "is" : "are";
  return `${listed(gaps)} ${is} not in the list, so what ${gaps.length === 1 ? "it holds" : "they hold"} would not be read. Add ${gaps.length === 1 ? "it" : "them"}, or read without ${gaps.length === 1 ? "it" : "them"}.`;
}

/** What the sign-in says when a typed app password is only white space. */
export const NO_APP_PASSWORD = "Type the app password. Spaces alone are not one.";

/** An app password as typed, with white space of every kind removed (GM-26.9, GM-26.10). */
export function appPassword(typed: string): string {
  return typed.replace(/\s/gu, "");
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
      return "Not started";
  }
}

/** What the size step says about the archive and the new mailbox. */
export function sizeNote(
  summary: TakeoutSummary | null | undefined,
  phase: ReadPhase | undefined,
  live = false,
): string {
  if (summary?.missing.includes("mail")) return "No mail in this archive. A snapshot.";
  if (summary) {
    return `${counted(summary.messages, "message", "messages")}${live ? ", live" : ""}. About ${counted(summary.serviceEstimate, "service", "services")}, an estimate.${live ? "" : " A snapshot."}`;
  }
  if (phase === "running" || phase === "paused") return "Reading…";
  return "After your mail is brought in.";
}

/** Where a saved file went: its name, and its whole folder so the user can find it. */
export function savedWhere(path: string): string {
  const at = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  if (at < 0) return path;
  return `${path.slice(at + 1)} in ${path.slice(0, at) || "/"}`;
}

/** The Prepare overview's line about the archive: its export's name with several files, or the first and last file read (GM-01.8). */
export function archiveLine(status: PrepareStatus): string {
  const first = status.fileName ?? "Takeout archive";
  const several = status.fileParts > 1;
  const name = several && status.fileExport ? status.fileExport : status.fileLastPart ? `${first} to ${status.fileLastPart}` : first;
  const size = fileSizeLabel(status.fileBytes, status.fileParts);
  return `Read-only. ${name}, ${size}. ${several ? "The files are" : "The file is"} unchanged.`;
}

const MISSING: Record<string, string> = {
  mail: "No mail was in this archive.",
  contacts: "No contacts were in this archive.",
  calendars: "No calendars were in this archive.",
};

/** The words for one part missing from the archive. */
function missingLine(key: string): string {
  return MISSING[key] ?? `${key} was not in this archive.`;
}

/** Size of the job: what was counted, and in words what was not there, with no zero shown as counted (DS-GM-27, DS-GM-28). */
export function sizeLines(summary: TakeoutSummary, live: boolean): { counts: string[]; notes: string[] } {
  const missing = new Set(summary.missing);
  const counts: string[] = [];
  const notes: string[] = [];
  if (missing.has("mail")) {
    notes.push(`${MISSING.mail} Mail cannot be moved from it. To move mail, export again with Mail ticked.`);
  } else {
    counts.push(counted(summary.messages, "message", "messages"), `Mailbox ${formatBytes(summary.mailboxBytes)}`);
  }
  if (live) {
    notes.push("Contacts and calendars are not read from Gmail. They need a Takeout archive, or can be skipped.");
  } else {
    if (missing.has("contacts")) notes.push(missingLine("contacts"));
    else counts.push(counted(summary.contacts, "contact", "contacts"));
    if (missing.has("calendars")) notes.push(missingLine("calendars"));
    else counts.push(counted(summary.calendars, "calendar", "calendars"));
  }
  if (!missing.has("mail")) counts.push(`About ${counted(summary.serviceEstimate, "service", "services")}, an estimate`);
  return { counts, notes };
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
  if (sentences.length === 0) return `${counted(row.count, "message", "messages")}.`;
  return sentences.join(" ");
}

/** The row's line: the kinds, then which guide it has. */
export function rowLine(row: FoundService): string {
  const kinds = kindsLine(row);
  if (row.guide === "yours") return `${kinds} Your own guide.`;
  if (row.guide === "none") return `${kinds} No guide yet.`;
  if (row.guide === "found") return `${kinds} A guide was found, not checked yet.`;
  if (row.guide === "flagged") return `${kinds} Guide flagged as wrong.`;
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

/** The first chosen file that was moved or deleted since it was chosen, if any (GM-01.13). */
export function movedFile(status: PrepareStatus) {
  return status.files.find((file) => file.missing);
}

/**
 * The line beside Prepare's steps: the archive this works from, or, when a
 * chosen file has been moved or deleted since, that file by name with what
 * to do (GM-01.13). A file that is gone has no size, so it is never called
 * unchanged.
 */
export function archiveAsideLine(status: PrepareStatus): string {
  const moved = movedFile(status);
  return moved ? missingArchiveLine(moved.name) : archiveLine(status);
}

/** The picked archive is gone from where it was picked (GM-01.13). */
export function missingArchiveLine(name: string): string {
  return `${name} is no longer where you picked it. It may have been moved or deleted. Choose it again, or forget it.`;
}

/** Cents as dollars, such as "$0.93". */
export function dollars(cents: number): string {
  return `$${(cents / 100).toFixed(2)}`;
}
