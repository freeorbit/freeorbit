export * from "./bindings";
export type { PluginCatalogCopy, PluginPart, PluginUi } from "./ui";
export {
  appWindow,
  openMailDraft,
  openWebAddress,
  pickFile,
  pickFiles,
  pickFolder,
  pickSaveTarget,
  pickedName,
  type FileFilter,
  copyText,
} from "./desktop";
export { useAction } from "./action";
export {
  notifyAssistantSaved,
  onAssistantSaved,
  onOpenAssistant,
  openAssistantPanel,
  useAssistantActions,
} from "./assistant";
export {
  notifyHandoverSent,
  onHandoverSent,
  onOpenHandover,
  openHandover,
  useHandoverTargets,
  type HandoverDone,
  type HandoverRequest,
} from "./handover";
export { useHiddenHelp } from "./help";
export { errorText, formatBytes, isWebAddress, longDate, percent } from "./format";
export { openPart, openPlugin, openSettings, partHref, pluginHref } from "./parts";
export { PartLink } from "./PartLink";
export { useAfterPause } from "./afterPause";
export { useJourneyLive } from "./journeyLive";
export { useLive, useLiveLoad, DATA_CHANGED, type PollHandlers } from "./live";
export { touches, JOBS, SETTINGS, pluginData, pluginJobs, pluginChat, type Changed, type Watch } from "./changes";

import type { CommandError } from "./bindings";

type CommandResult<T> = { status: "ok"; data: T } | { status: "error"; error: CommandError };

/** Turn a command result into its data, or throw with the backend's message. */
export async function unwrap<T>(result: Promise<CommandResult<T>>): Promise<T> {
  const settled = await result;
  if (settled.status === "error") throw new Error(settled.error.message);
  return settled.data;
}
