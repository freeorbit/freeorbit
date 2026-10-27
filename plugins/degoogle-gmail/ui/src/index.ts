import type { PluginUi } from "@dealphabet/plugin-client";

import { Overview } from "./pages/Overview.tsx";
import { placeholder } from "./pages/Placeholder.tsx";

// Parts from docs/design/direction.md. Pages are placeholders until their stories.
export const degoogleGmail: PluginUi = {
  id: "degoogle-gmail",
  name: "De-Google Gmail",
  overview: Overview,
  parts: [
    { id: "prepare", label: "Prepare", page: placeholder("Prepare") },
    { id: "move", label: "Move", page: placeholder("Move") },
    { id: "accounts", label: "Accounts", page: placeholder("Accounts") },
    { id: "finish", label: "Finish", page: placeholder("Finish") },
  ],
};
