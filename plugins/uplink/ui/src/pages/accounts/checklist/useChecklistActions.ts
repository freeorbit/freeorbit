import { useState } from "react";

import {
  commands,
  errorText,
  pickSaveTarget,
  unwrap,
  useAction,
  type ServiceAdded,
  type SuggestService,
  type ScanStatus,
} from "@freeorbit/plugin-client";

import { savedWhere } from "../../../text/format.ts";
import { PLUGIN } from "../../../plugin.ts";

type Direction = "earlier" | "later";

/** The Accounts page's actions on the scan and the checklist. Each hands the new scan status to `setStatus`. */
export function useChecklistActions(setStatus: (status: ScanStatus) => void) {
  const { busy, error, setError, run } = useAction();
  const [saved, setSaved] = useState<string | null>(null);

  // One change at a time. The reply is the new scan status.
  function apply(action: () => Promise<ScanStatus>) {
    return run(async () => setStatus(await action()));
  }

  // The status is polled slowly while nothing runs, so read it again at once.
  function changeJobs(action: () => Promise<unknown>) {
    return run(async () => {
      await action();
      setStatus(await unwrap(commands.uplinkScanStatus()));
    });
  }

  async function refresh() {
    try {
      setStatus(await unwrap(commands.uplinkScanStatus()));
    } catch (err) {
      setError(errorText(err));
    }
  }

  async function addService(name: string): Promise<ServiceAdded | null> {
    let added: ServiceAdded | null = null;
    await run(async () => {
      const result = await unwrap(commands.uplinkAddService(name));
      setStatus(result.scan);
      added = result;
    });
    return added;
  }

  async function exportChecklist() {
    setError(null);
    setSaved(null);
    try {
      const path = await pickSaveTarget({
        title: "Export the checklist",
        defaultPath: "gmail-checklist.md",
        filters: [
          { name: "Markdown", extensions: ["md"] },
          { name: "CSV", extensions: ["csv"] },
        ],
      });
      if (!path) return;
      const format = path.toLowerCase().endsWith(".csv") ? "csv" : "markdown";
      await run(async () => {
        await unwrap(commands.uplinkExportChecklist(format, path));
        setSaved(`Saved ${savedWhere(path)}.`);
      });
    } catch (err) {
      setError(errorText(err));
    }
  }

  return {
    busy,
    error,
    setError,
    refresh,
    addService,
    exportChecklist,
    saved,
    start: () => apply(() => unwrap(commands.uplinkStartScan())),
    pause: () => changeJobs(() => unwrap(commands.pauseJobs(PLUGIN))),
    resume: () => changeJobs(() => unwrap(commands.resumeJobs(PLUGIN))),
    setServiceStatus: (organization: string, statusId: string) =>
      apply(() => unwrap(commands.uplinkSetServiceStatus(organization, statusId))),
    splitService: (organization: string) => apply(() => unwrap(commands.uplinkSplitService(organization))),
    confirmSuggestions: (organization?: string) =>
      apply(() => unwrap(commands.uplinkConfirmSuggestions(organization ? [organization] : null))),
    suggestCategories: (services: SuggestService[]) =>
      apply(() => unwrap(commands.uplinkSuggestCategories(services))),
    setCategory: (organization: string, categoryId: string) =>
      apply(() => unwrap(commands.uplinkSetServiceCategory(organization, categoryId))),
    moveService: (organization: string, direction: Direction) =>
      apply(() => unwrap(commands.uplinkMoveService(organization, direction))),
    moveGroup: (categoryId: string, direction: Direction) =>
      apply(() => unwrap(commands.uplinkMoveCategory(categoryId, direction))),
    removeService: (organization: string) => apply(() => unwrap(commands.uplinkRemoveService(organization))),
    resetOrder: () => apply(() => unwrap(commands.uplinkResetServiceOrder())),
  };
}
