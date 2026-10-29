export * from "./bindings";
export type { PluginCatalogCopy, PluginPart, PluginUi } from "./ui";
export {
  isWebAddress,
  openWebAddress,
  pickFile,
  pickFolder,
  pickSaveTarget,
  type FileFilter,
} from "./desktop";
export { usePolled, type PollHandlers } from "./polling";

import type { CommandError } from "./bindings";

type CommandResult<T> = { status: "ok"; data: T } | { status: "error"; error: CommandError };

/** Turn a command result into its data, or throw with the backend's message. */
export async function unwrap<T>(result: Promise<CommandResult<T>>): Promise<T> {
  const settled = await result;
  if (settled.status === "error") throw new Error(settled.error.message);
  return settled.data;
}

/** The text to show for a caught error. */
export function errorText(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}
