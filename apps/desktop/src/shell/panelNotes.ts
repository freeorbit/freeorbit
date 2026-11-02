import type { AssistantPanel, ChatState } from "@dealphabet/plugin-client";

/** The panel's words for a tool in use, so where text goes is never left out. */
function toolLine(chat: ChatState): string {
  return chat.proposal?.tools.length ? " The service name goes to your tool." : "";
}

/** Says where what the user asks goes, for the line under the question box. */
export function whereItGoes(panel: AssistantPanel, chat: ChatState): string {
  if (panel.cloud) return `Runs at ${panel.server}. What you ask goes there.${toolLine(chat)}`;
  if (panel.onThisComputer) return `Runs on this computer.${toolLine(chat) || " Nothing is sent anywhere."}`;
  return `What you ask goes to ${panel.server}${panel.encrypted ? "" : " and is not encrypted"}.${toolLine(chat)}`;
}

/** Where the model runs, for the pill beside the model list. */
export function modelPlace(panel: AssistantPanel): string {
  if (panel.cloud) return "Cloud";
  return panel.onThisComputer ? "This computer" : "Another computer";
}
