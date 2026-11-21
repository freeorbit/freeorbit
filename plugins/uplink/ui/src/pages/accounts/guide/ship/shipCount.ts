import { unwrap } from "@freeorbit/plugin-client";
import { commands } from "@freeorbit/plugin-client/dev-bindings";

import { shownRows } from "./shipList.ts";

/** How many services the Shipping list shows, for its view's count (D-GM-156). Developer build only. */
export async function shipCount(): Promise<number> {
  const list = await unwrap(commands.uplinkShipList());
  return shownRows(list.rows, false).length;
}
