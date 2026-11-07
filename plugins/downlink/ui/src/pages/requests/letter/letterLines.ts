import { joinAnd } from "@freeorbit/ui-kit/format";

/** "your name" and "the address you use with them" as one sentence's subject, with is or are (TEST-009). */
export function blanksLine(blanks: string[]): string {
  const words = blanks.map((blank) => (blank.startsWith("your ") ? blank.replace("your ", "Your ") : blank));
  const joined = joinAnd(words);
  const subject = joined.charAt(0).toUpperCase() + joined.slice(1);
  return `${subject} ${blanks.length > 1 ? "are" : "is"} still blank. You can send without ${blanks.length > 1 ? "them" : "it"}.`;
}
