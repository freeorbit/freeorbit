import type { PluginUi } from "@dealphabet/plugin-client";
import { Icon } from "@dealphabet/ui-kit";
import { createElement } from "react";

import { PLUGIN } from "./constants.ts";
import { Accounts } from "./pages/accounts/Accounts.tsx";
import { Finish } from "./pages/finish/Finish.tsx";
import { Overview } from "./pages/Overview.tsx";
import { Move } from "./pages/move/Move.tsx";
import { Prepare } from "./pages/prepare/Prepare.tsx";

// Parts from docs/design/design-system.md.
export const degoogleGmail: PluginUi = {
  id: PLUGIN,
  name: "De-Google Gmail",
  icon: createElement(Icon, { name: "mail", size: "large" }),
  overview: Overview,
  parts: [
    { id: "prepare", label: "Prepare", page: Prepare },
    { id: "move", label: "Move", page: Move },
    { id: "accounts", label: "Accounts", page: Accounts },
    { id: "finish", label: "Finish", page: Finish },
  ],
  catalogCopy: {
    deleted: [
      "Your checklist and its status",
      "Your move progress and choices",
      "Mail headers saved on this computer",
    ],
    kept: [
      "Your Gmail account, and any mail in it",
      "Anything already copied to your new provider",
      "Backup files you saved",
    ],
    uninstallLead:
      "This removes the plugin from Dealphabet. It does not touch your Gmail or your new provider.",
    keepData: "Your checklist and move progress stay. Install it again later to carry on.",
    deleteData: "Removes the checklist and saved mail headers from this computer. This cannot be undone.",
    turnedOff:
      "Your checklist, your move progress, and saved mail headers stay on this computer. Turn it on to carry on where you left off.",
    whileOff: "Reads a Takeout archive you choose",
    deleteHint: "Deleting data does not touch your Gmail.",
  },
};
