import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  unwrap,
  useHiddenHelp,
  usePolled,
  type ScanStatus,
  type Tell,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, HelpStrip, Icon, PartHeader, Pill, Status } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { checklistLabel } from "../../format.ts";
import { accountsPart } from "../overviewParts.ts";
import { Checklist } from "./Checklist.tsx";
import { ScanTab } from "./ScanTab.tsx";
import { useSendTo } from "./SendTo.tsx";
import { scanNote, tellNote, type TabNote } from "./tabLabels.ts";
import { TellContacts } from "./tell/TellContacts.tsx";
import { tellStatus } from "./tell/tellStatus.ts";
import { useChecklistActions } from "./useChecklistActions.ts";
import styles from "./Accounts.module.css";

type Tab = "checklist" | "scan" | "contacts";

// Scan comes first, as the move does: the checklist fills from it (decided 2026-11-08).
const TABS: Tab[] = ["scan", "checklist", "contacts"];

const CHECKLIST_HELP =
  "Change the email on each service yourself, then mark what you did. Groups, the order, and the task tags are a suggestion: change any of them.";

function defaultTab(status: ScanStatus): Tab {
  return status.phase === "done" && status.services.length > 0 ? "checklist" : "scan";
}

/** Everything the page shows that it does not change itself, read in one poll. */
async function loadAccounts() {
  const [scan, tell, prepare] = await Promise.all([
    unwrap(commands.uplinkScanStatus()),
    unwrap(commands.uplinkTellState()),
    unwrap(commands.uplinkPrepareStatus()),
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
          unwrap(commands.uplinkScanStatus()),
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

/** A tab's note: a status with its icon, or a plain count that is bold on the open tab. */
function Note({ note }: { note: TabNote }) {
  if (!note) return null;
  return <span className={styles.tabStatus}>{note.state ? <Status state={note.state}>{note.text}</Status> : note.text}</span>;
}

// gm-accounts. Three tabs: the scan, the checklist, and telling contacts, in that order (GM-13 to GM-20, GM-27, GM-31, GM-32).
export function Accounts() {
  const [tab, setTab] = useSavedTab();
  const [status, setStatus] = useState<ScanStatus | null>(null);
  const [tell, setTell] = useState<Tell | null>(null);
  const [fromGmail, setFromGmail] = useState(false);
  const actions = useChecklistActions(setStatus);
  const { busy, error, setError } = actions;
  const sendTo = useSendTo(busy);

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
  const help = useHiddenHelp(PLUGIN, "accounts.checklist");

  return (
    <div className={styles.page}>
      <PartHeader
        plugin="Uplink"
        pluginHref={`#/plugins/${PLUGIN}`}
        title="Accounts"
        pill={<Pill tone={part.state}>{part.status}</Pill>}
      />
      <div className={styles.tabs} role="tablist">
        <button type="button" role="tab" aria-selected={tab === "scan"} onClick={() => setTab("scan")}>
          Scan
          <Note note={status ? scanNote(phase, status.done, status.total) : null} />
        </button>
        <button type="button" role="tab" aria-selected={tab === "checklist"} onClick={() => setTab("checklist")}>
          Checklist
          <Note note={checklistLabel(services) ? { text: checklistLabel(services).trim() } : null} />
        </button>
        <button type="button" role="tab" aria-selected={tab === "contacts"} onClick={() => setTab("contacts")}>
          Tell your contacts
          <Note note={tellNote(tellSummary)} />
        </button>
        <span className={styles.tabActions}>
          {/* A hidden help strip comes back from the end of the tab row, as gm-accounts-help-hidden draws it. */}
          {tab === "checklist" && help.hidden && (
            <Button variant="text" size="small" onClick={() => void help.set(false)}>
              About this step
            </Button>
          )}
          {services.length > 0 && (
            <>
              {sendTo.buttons}
              <Button size="small" onClick={() => void actions.exportChecklist()} disabled={busy}>
                <Icon name="export" size="small" />
                Export
              </Button>
            </>
          )}
        </span>
      </div>
      {sendTo.line}
      {actions.saved && (
        <p className={styles.saved} role="status">
          {actions.saved}
        </p>
      )}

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
          {help.hidden === false && (
            <HelpStrip title="About the checklist" hidden={false} onHide={() => void help.set(true)} onShow={() => void help.set(false)}>
              {CHECKLIST_HELP}
            </HelpStrip>
          )}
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
