import { openWebAddress } from "@freeorbit/plugin-client";

/** Open a guide or source link. Shipped links are https only; the guide draws any other address as text (D-PW-021). */
export function openLink(address: string) {
  void openWebAddress(address);
}
