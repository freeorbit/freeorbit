import { isWebAddress } from "@dealphabet/plugin-client/format";

/** The same rule as the backend: a bare address gets `https://`, any other scheme is refused. */
export function webAddress(typed: string): string | null {
  const value = typed.trim();
  if (isWebAddress(value)) return value;
  if (/^[a-z][a-z0-9+-]*:/i.test(value)) return null;
  const address = `https://${value}`;
  return isWebAddress(address) ? address : null;
}
