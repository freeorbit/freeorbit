import { isWebAddress } from "@freeorbit/plugin-client/format";

/** The same rule as the backend: a bare address gets `https://`, any other scheme is refused. */
export function webAddress(typed: string): string | null {
  const value = typed.trim();
  if (isWebAddress(value)) return value;
  if (/^[a-z][a-z0-9+-]*:/i.test(value)) return null;
  const address = `https://${value}`;
  return isWebAddress(address) ? address : null;
}

/** A link button's address, as the backend keeps it: a web address, or a `mailto:` one as typed (D-APP-058). */
export function buttonAddress(typed: string): string | null {
  const value = typed.trim();
  if (/^mailto:/i.test(value)) {
    const rest = value.slice(7);
    return rest !== "" && !rest.startsWith("?") && !/\s/.test(rest) ? value : null;
  }
  return webAddress(value);
}
