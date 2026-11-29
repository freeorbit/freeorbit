/**
 * The plugins the catalog shows as Coming later. They cannot be selected or
 * installed. A placeholder until a plugin's Step 1 picks the next one:
 * docs/log/open-questions.md, "Which plugins come after Downlink" (UI-012).
 * freeorbit.org lists the same ideas from this file, with `about` (D-APP-133),
 * so it holds plain data and imports nothing (ARCH-015).
 */
export const LATER = [
  { name: "Leave Google Drive", detail: "Not built yet.", about: "Your files, moved to storage you choose." },
  { name: "Leave Google Photos", detail: "Not built yet.", about: "Every photo and album, with their dates kept." },
] as const;
