import { openMailDraft, openWebAddress } from "@freeorbit/plugin-client";

/** Open a guide link: https in the browser, mailto as a draft the user sends. The guide draws any other address as text (D-APP-058). */
export function openLink(address: string) {
  if (address.toLowerCase().startsWith("mailto:")) void openMailDraft(address);
  else void openWebAddress(address);
}
