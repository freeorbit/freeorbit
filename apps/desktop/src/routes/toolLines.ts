import type { ToolUseState } from "@dealphabet/plugin-client";

/** A server's host, as a line can say it in few words. */
export function hostOf(server: string): string {
  try {
    return new URL(server).hostname;
  } catch {
    return server;
  }
}

/** What the line uses now, or what really stands in its way (APP-33). */
export function usesNote(line: ToolUseState): string {
  if (line.chosen) return `Uses ${line.chosen.tool} on ${hostOf(line.chosen.server)}.`;
  if (line.reach === "assistantOff") return "Turn the assistant on to use this.";
  if (line.reach === "noServers") return "No tool server is connected.";
  if (line.reach === "notAnswering") return "Your tool servers are not answering.";
  return line.options.length > 0 ? "Pick the tool to use." : "No tool on your servers fits.";
}
