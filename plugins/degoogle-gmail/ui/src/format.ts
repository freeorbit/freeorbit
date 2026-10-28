import type { JobSnapshot, PrepareStatus, ReadPhase, TakeoutSummary } from "@dealphabet/plugin-client";

export function grouped(n: number): string {
  return n.toLocaleString("en-US");
}

export function counted(n: number, one: string, many: string): string {
  return `${grouped(n)} ${n === 1 ? one : many}`;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`;
}

export function fileSizeLabel(bytes: number, parts: number): string {
  const size = formatBytes(bytes);
  if (parts > 1) return `${parts} parts, ${size}`;
  return size;
}

export function percent(done: number, total: number): string {
  if (total <= 0) return "Running";
  const value = Math.min(100, Math.round((done / total) * 100));
  return `${value}%`;
}

export function jobMeta(job: JobSnapshot): string {
  if (job.state === "paused") return "Paused";
  return percent(job.done, job.total);
}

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

export function sizeNote(summary: TakeoutSummary | null | undefined, phase: ReadPhase | undefined): string {
  if (summary) {
    return `${counted(summary.messages, "message", "messages")}. About ${counted(summary.serviceEstimate, "service", "services")}, an estimate. A snapshot.`;
  }
  if (phase === "running" || phase === "paused") return "Reading…";
  return "Not yet";
}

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

export function missingLine(key: string): string {
  return MISSING[key] ?? `${key} was not in this archive.`;
}
