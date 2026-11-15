/**
 * Whether a guide link opens: an https address with a host, or a mailto
 * address. Any other address, http included, shows as plain text (APP-24.10,
 * D-APP-058).
 */
export function guideLinkOpens(address: string): boolean {
  if (/\s/.test(address)) return false;
  if (/^mailto:[^?]+/i.test(address)) return true;
  const match = /^https:\/\/([^/?#]*)/i.exec(address);
  return !!match && match[1] !== "";
}
