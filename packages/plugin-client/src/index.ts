export * from "./bindings";
export type { PluginCatalogCopy, PluginPart, PluginUi } from "./ui";

import type { CommandError } from "./bindings";

type CommandResult<T> = { status: "ok"; data: T } | { status: "error"; error: CommandError };

/** Turn a command result into its data, or throw with the backend's message. */
export async function unwrap<T>(result: Promise<CommandResult<T>>): Promise<T> {
  const settled = await result;
  if (settled.status === "error") throw new Error(settled.error.message);
  return settled.data;
}
