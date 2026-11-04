// A mail draft's address, per RFC 6068. Some mail apps cut off a long
// address, so a letter longer than this opens with the subject only and the
// page says to paste it (decided in Step 3).
export const MAX_DRAFT = 1800;

/** The `mailto:` address for a letter, and whether the body had to be left out. */
export function mailDraft(to: string, subject: string, body: string): { address: string; bodyLeftOut: boolean } {
  const head = `mailto:${encodeURIComponent(to).replace(/%40/g, "@")}?subject=${encodeURIComponent(subject)}`;
  const full = `${head}&body=${encodeURIComponent(body.replace(/\r?\n/g, "\r\n"))}`;
  return full.length <= MAX_DRAFT ? { address: full, bodyLeftOut: false } : { address: head, bodyLeftOut: true };
}

/** The subject line a request letter is sent with. */
export function draftSubject(rights: string[]): string {
  return rights.length ? `Data protection request: ${rights.join(", ").toLowerCase()}` : "Data protection request";
}
