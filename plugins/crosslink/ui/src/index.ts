import type { PluginUi } from "@freeorbit/plugin-client";
import { Icon } from "@freeorbit/ui-kit";
import { createElement } from "react";

import { PLUGIN } from "./plugin.ts";
import { Overview } from "./pages/overview/Overview.tsx";
import { Prepare } from "./pages/prepare/Prepare.tsx";

// Parts from docs/plugins/crosslink/design/screens.md. CH-97 builds the
// overview and Prepare; each source's page comes with CH-98.
export const crosslink: PluginUi = {
  id: PLUGIN,
  name: "Crosslink",
  icon: createElement(Icon, { name: "passwords", size: "large" }),
  overview: Overview,
  parts: [{ id: "prepare", label: "Prepare", page: Prepare }],
  catalogCopy: {
    deleted: ["The places your sign-ins are, and the names you gave them", "Your picks, and each step's status and day"],
    kept: ["Your password manager and authenticator, and everything in them", "Your browsers and their saved passwords"],
    uninstallLead: "This removes the plugin from Freeorbit. It changes nothing in your browsers, manager, or authenticator.",
    keepData: "Your sources and steps stay. Install it again later to carry on.",
    deleteData: "Removes your sources, picks, and steps from this computer. This cannot be undone.",
    turnedOff: "Your sources and steps stay on this computer. Turn it on to carry on where you left off.",
    whileOff: "Shows where your move stands when you open it",
    deleteHint: "Deleting data changes nothing in your browsers or your manager.",
  },
};
