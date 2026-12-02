/**
 * Why the two entries are refused, or null. The core owns the passphrase rule
 * (D-APP-064) and says why it refuses one; only the second entry is the
 * dialog's own. NFC and NFD of the same text match, as the core reads them.
 */
export function entriesDiffer(passphrase: string, again: string): string | null {
  return passphrase.normalize("NFC") === again.normalize("NFC") ? null : "The two passphrases do not match.";
}

/** What to connect again after a restore, one line each (APP-21.4). A backup holds no key or password. */
export function reconnectLines(restored: { plugins: string[]; claude?: boolean; cloudHost?: string | null }): string[] {
  const lines = restored.plugins.map((name) => `Sign in again in ${name}. Its password was not in the backup.`);
  if (restored.claude) lines.push("Enter your Claude API key again, in Settings, under Assistant.");
  if (restored.cloudHost) lines.push(`Enter the API key for ${restored.cloudHost} again, in Settings, under Assistant.`);
  return lines;
}
