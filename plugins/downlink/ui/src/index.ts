import type { PluginUi } from "@freeorbit/plugin-client";
import { Icon } from "@freeorbit/ui-kit";
import { createElement } from "react";

import { PLUGIN } from "./plugin.ts";
import { Overview } from "./pages/overview/Overview.tsx";
import { Prepare } from "./pages/prepare/Prepare.tsx";
import { Requests } from "./pages/requests/Requests.tsx";

// Parts from docs/plugins/downlink/design/screens.md. Requests holds Ask, Wait, and Follow up.
export const downlink: PluginUi = {
  id: PLUGIN,
  name: "Downlink",
  icon: createElement(Icon, { name: "dataRequests", size: "large" }),
  overview: Overview,
  parts: [
    { id: "prepare", label: "Prepare", page: Prepare },
    { id: "requests", label: "Requests", page: Requests },
  ],
  catalogCopy: {
    deleted: [
      "Where you live",
      "Your companies, the details you gave them, and your requests with their letters and dates",
    ],
    kept: ["Letters you already sent, and anything a company holds", "Files you saved yourself"],
    uninstallLead: "This removes the plugin from Freeorbit. It does not contact any company.",
    keepData: "Your requests and their dates stay. Install it again later to carry on.",
    deleteData: "Removes your requests, letters, and dates from this computer. This cannot be undone.",
    turnedOff:
      "Your requests and their dates stay on this computer. Turn it on to carry on where you left off.",
    whileOff: "Works out due dates when you open it",
    deleteHint: "Deleting data does not unsend a letter or contact any company.",
  },
};
