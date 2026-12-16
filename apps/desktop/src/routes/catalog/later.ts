/**
 * The plugins the catalog shows as Coming later. They cannot be selected or
 * installed. Crosslink stays here until it ships (D-PW-038); a debug build,
 * which lists it as built in, leaves it out here.
 * freeorbit.org lists the same ideas from this file, with `about`, and the
 * roadmap's Ideas match them (D-APP-133, D-APP-136),
 * so it holds plain data and imports nothing (ARCH-015).
 */
export const LATER = [
  { name: "Leave Google Drive", detail: "Not built yet.", about: "Your files, moved to storage you choose." },
  { name: "Leave Google Photos", detail: "Not built yet.", about: "Every photo and album, with their dates kept." },
  { name: "Leave Outlook or Yahoo mail", detail: "Not built yet.", about: "Uplink's move, for another mailbox." },
  { name: "Crosslink", detail: "Being built.", about: "Your passwords, passkeys, and two-factor codes, moved to apps you choose." },
] as const;
