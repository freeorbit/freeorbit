/** The text to show for a caught error. */
export function errorText(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

/** Progress as "42%", or "Running" while the total is not known. */
export function percent(done: number, total: number): string {
  if (total <= 0) return "Running";
  const value = Math.min(100, Math.round((done / total) * 100));
  return `${value}%`;
}

/** A short size, counted in thousands as core's `format_bytes` does, so a size reads the same on every screen. */
export function formatBytes(bytes: number): string {
  if (bytes < 1000) return `${bytes} B`;
  const kb = bytes / 1000;
  if (kb < 1000) return `${Math.round(kb)} KB`;
  const mb = kb / 1000;
  if (mb >= 1000) return `${(mb / 1000).toFixed(1)} GB`;
  return mb >= 10 ? `${Math.round(mb)} MB` : `${mb.toFixed(1)} MB`;
}

/** A date from Unix seconds, as "2 November 2026" in the user's own order. */
export function longDate(seconds: number): string {
  return new Date(seconds * 1000).toLocaleDateString(undefined, {
    day: "numeric",
    month: "long",
    year: "numeric",
  });
}

/** The backend's rule: http or https, a host, and no whitespace anywhere. */
export function isWebAddress(address: string): boolean {
  const match = /^https?:\/\/([^/?#]*)/i.exec(address);
  return !!match && match[1] !== "" && !/\s/.test(address);
}

/** Where a save dialog starts: a bare file name goes in `folder`; a path
 *  that names its own folder, or no folder to add, is kept as given. */
export function saveStartPath(defaultPath: string | undefined, folder: string | null): string | undefined {
  if (!folder || (defaultPath !== undefined && /[\\/]/.test(defaultPath))) return defaultPath;
  const sep = folder.includes("\\") && !folder.includes("/") ? "\\" : "/";
  const base = folder.endsWith(sep) ? folder : folder + sep;
  return defaultPath === undefined ? base : base + defaultPath;
}
