import { joinAnd } from "@freeorbit/ui-kit/format";

/** The template blanks still in a text, such as "[your name]", as their words (DR-07, DR-12, DR-13). */
export function blanksIn(text: string, words: string[]): string[] {
  return words.filter((word) => text.includes(`[${word}]`));
}

/** "your name" and "the address you use with them" as one sentence's subject, with is or are (TEST-009). */
export function blanksLine(blanks: string[]): string {
  const words = blanks.map((blank) => (blank.startsWith("your ") ? blank.replace("your ", "Your ") : blank));
  const joined = joinAnd(words);
  const subject = joined.charAt(0).toUpperCase() + joined.slice(1);
  return `${subject} ${blanks.length > 1 ? "are" : "is"} still blank. You can send without ${blanks.length > 1 ? "them" : "it"}.`;
}
