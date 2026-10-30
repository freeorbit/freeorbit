import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  pickSaveTarget,
  unwrap,
  usePolled,
  type GmailServiceAdded,
  type ScanStatus,
} from "@dealphabet/plugin-client";
import { PartHeader, Pill } from "@dealphabet/ui-kit";

import { checklistLabel, percent } from "../format.ts";
import { StepHelp } from "../StepHelp.tsx";
import { Checklist } from "./Checklist.tsx";
import { ScanTab } from "./ScanTab.tsx";
import { TellContacts, tellStatus } from "./TellContacts.tsx";
import styles from "./Accounts.module.css";

const PLUGIN = "degoogle-gmail";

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
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [advanced, setAdvanced] = useState(false);

  useEffect(() => {
    let gone = false;
    void unwrap(commands.appState())
      .then((state) => {
        if (!gone) setAdvanced(state.advancedMode);
      })
      .catch(() => {
        // Without the app state, Export stays hidden.
      });
    return () => {
      gone = true;
    };
  }, []);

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

  usePolled(() => unwrap(commands.gmailScanStatus()), 1000, {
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
        {advanced && services.length > 0 && (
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

      {error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}
    </div>
  );

  async function start() {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailStartScan()));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  async function pause() {
    setBusy(true);
    try {
      await unwrap(commands.pauseJobs(PLUGIN));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  async function resume() {
    setBusy(true);
    try {
      await unwrap(commands.resumeJobs(PLUGIN));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  async function refresh() {
    try {
      setStatus(await unwrap(commands.gmailScanStatus()));
    } catch (err) {
      setError(errorText(err));
    }
  }

  async function setServiceStatus(organization: string, statusId: string) {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailSetServiceStatus(organization, statusId)));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  async function setCategory(organization: string, categoryId: string) {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailSetServiceCategory(organization, categoryId)));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  async function moveService(organization: string, direction: "earlier" | "later") {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailMoveService(organization, direction)));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  async function moveGroup(categoryId: string, direction: "earlier" | "later") {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailMoveCategory(categoryId, direction)));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  async function addService(name: string): Promise<GmailServiceAdded | null> {
    setBusy(true);
    setError(null);
    try {
      const added = await unwrap(commands.gmailAddService(name));
      setStatus(added.scan);
      return added;
    } catch (err) {
      setError(errorText(err));
      return null;
    } finally {
      setBusy(false);
    }
  }

  async function removeService(organization: string): Promise<boolean> {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailRemoveService(organization)));
      return true;
    } catch (err) {
      setError(errorText(err));
      return false;
    } finally {
      setBusy(false);
    }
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
      setBusy(true);
      const format = path.toLowerCase().endsWith(".csv") ? "csv" : "markdown";
      await unwrap(commands.gmailExportChecklist(format, path));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  async function resetOrder() {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailResetServiceOrder()));
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }
}
