import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  percent,
  unwrap,
  usePolled,
  type ScanStatus,
  type Tell,
} from "@dealphabet/plugin-client";
import { ErrorLine, PartHeader, Pill } from "@dealphabet/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { checklistLabel } from "../../format.ts";
import { StepHelp } from "../../StepHelp.tsx";
import { accountsPart } from "../overviewParts.ts";
import { Checklist } from "./Checklist.tsx";
import { ScanTab } from "./ScanTab.tsx";
import { TellContacts } from "./tell/TellContacts.tsx";
import { tellStatus } from "./tell/tellStatus.ts";
import { useChecklistActions } from "./useChecklistActions.ts";
import styles from "./Accounts.module.css";

type Tab = "checklist" | "scan" | "contacts";

const TABS: Tab[] = ["checklist", "scan", "contacts"];

const CHECKLIST_HELP =
  "Change the email on each service yourself, then mark what you did. Groups and the order are a suggestion: move or reorder anything.";

function defaultTab(status: ScanStatus): Tab {
  return status.phase === "done" && status.services.length > 0 ? "checklist" : "scan";
}

/** Everything the page shows that it does not change itself, read in one poll. */
async function loadAccounts() {
  const [scan, tell, prepare] = await Promise.all([
    unwrap(commands.gmailScanStatus()),
    unwrap(commands.gmailTellState()),
    unwrap(commands.gmailPrepareStatus()),
  ]);
  return { scan, tell, fromGmail: prepare.mailFromGmail };
}

/** The open tab: the one saved for this part, or the one the scan suggests. Null until that is known. */
function useSavedTab() {
  const [tab, setTabState] = useState<Tab | null>(null);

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

  return [tab, setTab] as const;
}

// gm-accounts. Three tabs: the scan, the checklist, and telling contacts (GM-13 to GM-20, GM-27, GM-31, GM-32).
export function Accounts() {
  const [tab, setTab] = useSavedTab();
  const [status, setStatus] = useState<ScanStatus | null>(null);
  const [tell, setTell] = useState<Tell | null>(null);
  const [fromGmail, setFromGmail] = useState(false);
  const actions = useChecklistActions(setStatus);
  const { busy, error, setError } = actions;

  usePolled(loadAccounts, (last) => (last?.scan.phase === "running" ? 1000 : 5000), {
    onData: (next) => {
      setStatus(next.scan);
      setTell(next.tell);
      setFromGmail(next.fromGmail);
      setError(null);
    },
    onError: (err) => setError(errorText(err)),
  });

  const phase = status?.phase ?? "need-archive";
  const services = status?.services ?? [];
  const part = accountsPart(services, status?.phase, tell);
  const tellSummary = tellStatus(tell);

  return (
    <div className={styles.page}>
      <PartHeader
        plugin="De-Google Gmail"
        pluginHref={`#/plugins/${PLUGIN}`}
        title="Accounts"
        pill={<Pill tone={part.state}>{part.status}</Pill>}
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
          <button type="button" className={styles.export} onClick={() => void actions.exportChecklist()} disabled={busy}>
            Export
          </button>
        )}
      </div>

      {tab === "scan" && (
        <ScanTab
          status={status}
          fromGmail={fromGmail}
          busy={busy}
          onStart={() => void actions.start()}
          onPause={() => void actions.pause()}
          onResume={() => void actions.resume()}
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
              onCategory={(organization, categoryId) => void actions.setCategory(organization, categoryId)}
              onStatus={(organization, statusId) => void actions.setServiceStatus(organization, statusId)}
              onMove={(organization, direction) => void actions.moveService(organization, direction)}
              onMoveGroup={(categoryId, direction) => void actions.moveGroup(categoryId, direction)}
              onReset={() => void actions.resetOrder()}
              onAdd={actions.addService}
              onRemove={actions.removeService}
              onGuideChanged={() => void actions.refresh()}
            />
          )}
        </section>
      )}

      {tab === "contacts" && <TellContacts onChange={setTell} />}

      <ErrorLine text={error} />
    </div>
  );
}
