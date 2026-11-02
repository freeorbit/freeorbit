import {
  commands,
  errorText,
  pickSaveTarget,
  unwrap,
  useAction,
  type GmailServiceAdded,
  type ScanStatus,
} from "@dealphabet/plugin-client";

import { PLUGIN } from "../../plugin.ts";

type Direction = "earlier" | "later";

/** The Accounts page's actions on the scan and the checklist. Each hands the new scan status to `setStatus`. */
export function useChecklistActions(setStatus: (status: ScanStatus) => void) {
  const { busy, error, setError, run } = useAction();

  // One change at a time. The reply is the new scan status.
  function apply(action: () => Promise<ScanStatus>) {
    return run(async () => setStatus(await action()));
  }

  // The status is polled slowly while nothing runs, so read it again at once.
  function changeJobs(action: () => Promise<unknown>) {
    return run(async () => {
      await action();
      setStatus(await unwrap(commands.gmailScanStatus()));
    });
  }

  async function refresh() {
    try {
      setStatus(await unwrap(commands.gmailScanStatus()));
    } catch (err) {
      setError(errorText(err));
    }
  }

  async function addService(name: string): Promise<GmailServiceAdded | null> {
    let added: GmailServiceAdded | null = null;
    await run(async () => {
      const result = await unwrap(commands.gmailAddService(name));
      setStatus(result.scan);
      added = result;
    });
    return added;
  }

  async function exportChecklist() {
    setError(null);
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
      await run(() => unwrap(commands.gmailExportChecklist(format, path)));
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
    start: () => apply(() => unwrap(commands.gmailStartScan())),
    pause: () => changeJobs(() => unwrap(commands.pauseJobs(PLUGIN))),
    resume: () => changeJobs(() => unwrap(commands.resumeJobs(PLUGIN))),
    setServiceStatus: (organization: string, statusId: string) =>
      apply(() => unwrap(commands.gmailSetServiceStatus(organization, statusId))),
    setCategory: (organization: string, categoryId: string) =>
      apply(() => unwrap(commands.gmailSetServiceCategory(organization, categoryId))),
    moveService: (organization: string, direction: Direction) =>
      apply(() => unwrap(commands.gmailMoveService(organization, direction))),
    moveGroup: (categoryId: string, direction: Direction) =>
      apply(() => unwrap(commands.gmailMoveCategory(categoryId, direction))),
    removeService: (organization: string) => apply(() => unwrap(commands.gmailRemoveService(organization))),
    resetOrder: () => apply(() => unwrap(commands.gmailResetServiceOrder())),
  };
}
