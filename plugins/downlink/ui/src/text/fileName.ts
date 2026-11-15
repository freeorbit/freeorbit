/**
 * A company name made safe for a save dialog's suggested file name (SEC-088):
 * no folder separators or drive colons, and no leading dots, so a sender's
 * name cannot pick the folder or hide the file.
 */
export function safeFileName(name: string): string {
  const cleaned = name.replace(/[/\\:]/g, "-").replace(/^[.\s]+/, "").trim();
  return cleaned === "" ? "Downlink" : cleaned;
}
