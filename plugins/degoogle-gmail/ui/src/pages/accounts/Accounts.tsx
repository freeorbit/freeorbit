import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  percent,
  pickSaveTarget,
  unwrap,
  useAction,
  usePolled,
  type GmailServiceAdded,
  type ScanStatus,
} from "@dealphabet/plugin-client";
import { ErrorLine, PartHeader, Pill } from "@dealphabet/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { checklistLabel } from "../../format.ts";
import { StepHelp } from "../../StepHelp.tsx";
import { Checklist } from "./Checklist.tsx";
import { ScanTab } from "./ScanTab.tsx";
import { TellContacts } from "./tell/TellContacts.tsx";
import { tellStatus } from "./tell/tellStatus.ts";
import styles from "./Accounts.module.css";

type Tab = "checklist" | "scan" | "contacts";

const TABS: Tab[] = ["checklist", "scan", "contacts"];

const CHECKLIST_HELP =
  "Change the email on each service yourself, then mark what you did. Groups and the order are a suggestion: move or reorder anything.";

function defaultTab(status: ScanStatus): Tab {
  return status.phase === "done" && status.services.length > 0 ? "checklist" : "scan";
}

// gm-accounts. Three tabs: the scan, the checklist, and telling contacts (GM-13 to GM-20, GM-27, GM-31, GM-32).
export function Accounts() {
  const [tab, setTabState] = useState<Tab | null>(null);
  const [tellSummary, setTellSummary] = useState("");
  const [status, setStatus] = useState<ScanStatus | null>(null);
  const { busy, error, setError, run } = useAction();

  useEffect(() => {
    let gone = false;
    void (async () => {
      try {
        const [place, first] = await Promise.all([
          unwrap(commands.journeyPlace()),
          unwrap(commands.gmailScanStatus()),
        ]);
        if (gone) return;
        const saved = place?.pluginId === PLUGIN && place.part === "accounts" ? place.item : "";
        setTabState(TABS.find((id) => id === saved) ?? defaultTab(first));
      } catch {
        if (!gone) setTabState("scan");
      }
    })();
    return () => {
      gone = true;
    };
  }, []);

  function setTab(next: Tab) {
    setTabState(next);
    void unwrap(commands.setJourneyPlace(PLUGIN, "accounts", next)).catch(() => {
      // The tab still changes. Resume then opens the tab saved before.
    });
  }

  usePolled(() => unwrap(commands.gmailScanStatus()), (last) => (last?.phase === "running" ? 1000 : 5000), {
    onData: (next) => {
      setStatus(next);
      setError(null);
    },
    onError: (err) => setError(errorText(err)),
  });

  const phase = status?.phase ?? "need-archive";
  const services = status?.services ?? [];

  const started = phase !== "need-archive" && phase !== "idle";

  return (
    <div className={styles.page}>
      <PartHeader
        plugin="De-Google Gmail"
        pluginHref={`#/plugins/${PLUGIN}`}
        title="Accounts"
        pill={<Pill tone={started ? "progress" : "none"}>{started ? "In progress" : "Not started"}</Pill>}
      />
      <div className={styles.tabs} role="tablist">
        <button type="button" role="tab" aria-selected={tab === "checklist"} onClick={() => setTab("checklist")}>
          Checklist{checklistLabel(services)}
        </button>
        <button type="button" role="tab" aria-selected={tab === "scan"} onClick={() => setTab("scan")}>
          {phase === "running" && status ? `Scan ${percent(status.done, status.total)}` : "Scan"}
        </button>
        <button type="button" role="tab" aria-selected={tab === "contacts"} onClick={() => setTab("contacts")}>
          Tell your contacts{tellSummary ? <span className={styles.tabStatus}> {tellSummary}</span> : null}
        </button>
        {services.length > 0 && (
          <button type="button" className={styles.export} onClick={() => void exportChecklist()} disabled={busy}>
            Export
          </button>
        )}
      </div>

      {tab === "scan" && (
        <ScanTab
          status={status}
          busy={busy}
          onStart={() => void start()}
          onPause={() => void pause()}
          onResume={() => void resume()}
          onOpenChecklist={() => setTab("checklist")}
        />
      )}

      {tab === "checklist" && (
        <section className={styles.checklist}>
          <StepHelp stepId="accounts.checklist" title="About the checklist">
            {CHECKLIST_HELP}
          </StepHelp>
          {services.length === 0 ? (
            <p>The checklist fills in as the scan goes.</p>
          ) : (
            <Checklist
              rows={services}
              order={status?.order ?? "suggested"}
              categories={status?.categories ?? []}
              busy={busy}
              onCategory={(organization, categoryId) => void setCategory(organization, categoryId)}
              onStatus={(organization, statusId) => void setServiceStatus(organization, statusId)}
              onMove={(organization, direction) => void moveService(organization, direction)}
              onMoveGroup={(categoryId, direction) => void moveGroup(categoryId, direction)}
              onReset={() => void resetOrder()}
              onAdd={addService}
              onRemove={removeService}
              onGuideChanged={() => void refresh()}
            />
          )}
        </section>
      )}

      {tab === "contacts" && <TellContacts onChange={(tell) => setTellSummary(tellStatus(tell))} />}

      <ErrorLine text={error} />
    </div>
  );

  // One change at a time. The reply is the new scan status.
  function apply(action: () => Promise<ScanStatus>) {
    return run(async () => setStatus(await action()));
  }

  async function start() {
    await apply(() => unwrap(commands.gmailStartScan()));
  }

  async function pause() {
    await changeJobs(() => unwrap(commands.pauseJobs(PLUGIN)));
  }

  async function resume() {
    await changeJobs(() => unwrap(commands.resumeJobs(PLUGIN)));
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

  async function setServiceStatus(organization: string, statusId: string) {
    await apply(() => unwrap(commands.gmailSetServiceStatus(organization, statusId)));
  }

  async function setCategory(organization: string, categoryId: string) {
    await apply(() => unwrap(commands.gmailSetServiceCategory(organization, categoryId)));
  }

  async function moveService(organization: string, direction: "earlier" | "later") {
    await apply(() => unwrap(commands.gmailMoveService(organization, direction)));
  }

  async function moveGroup(categoryId: string, direction: "earlier" | "later") {
    await apply(() => unwrap(commands.gmailMoveCategory(categoryId, direction)));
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

  function removeService(organization: string): Promise<boolean> {
    return apply(() => unwrap(commands.gmailRemoveService(organization)));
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

  async function resetOrder() {
    await apply(() => unwrap(commands.gmailResetServiceOrder()));
  }
}
