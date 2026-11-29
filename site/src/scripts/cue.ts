// The explainer's caption lines (D-APP-141): pnpm media:video writes each one
// as its scene's label in a `label` span, then the sentence. The site draws the
// label small above the sentence.

/** A caption line split into its scene's label, when it leads with one, and the sentence. */
export function splitCue(text: string): { label: string | null; sentence: string } {
  const parts = /^<c\.label>(.*?)<\/c>\n([\s\S]*)$/.exec(text);
  return parts ? { label: parts[1]!, sentence: parts[2]! } : { label: null, sentence: text };
}
