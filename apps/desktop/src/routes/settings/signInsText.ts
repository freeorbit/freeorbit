import type { SignIn, SignInsRemoved } from "@freeorbit/plugin-client";

/** "Uplink: the Gmail app password" (APP-49.2). */
export function signInLine(signIn: SignIn): string {
  return `${signIn.owner}: ${signIn.label}`;
}

/** The row's value: how many are saved. */
export function savedCount(count: number): string {
  if (count === 0) return "None saved";
  return `${count} in this computer's keychain`;
}

/** The confirm's title. */
export function removeTitle(count: number): string {
  return count === 1 ? "Remove 1 sign-in?" : `Remove ${count} sign-ins?`;
}

/** The row's note: what to do now, or what the last Remove all left (APP-49.5). */
export function signInsNote(count: number, last: SignInsRemoved | null): string {
  if (last && last.kept.length > 0) {
    const names = last.kept.map((kept) => kept.signIn.label);
    const first = names[0] ?? "";
    const who = names.length === 1 ? `${capital(first)} was` : `${names.length} sign-ins were`;
    const rest = last.removed === 1 ? "The other 1 was removed." : `The other ${last.removed} were removed.`;
    return `${who} not removed. ${last.kept[0]?.reason ?? ""} ${last.removed > 0 ? rest : ""}`.trim();
  }
  if (count === 0) return "Freeorbit has nothing in this computer's keychain.";
  return "Remove them before you uninstall Freeorbit. Your data and settings stay.";
}

function capital(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}
