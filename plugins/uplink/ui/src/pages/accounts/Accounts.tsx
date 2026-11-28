import { useEffect, useState, type ReactNode } from "react";

import {
  commands,
  unwrap,
  useHiddenHelp,
  useLiveLoad,
  pluginJobs,
  type GuidesView,
  type ScanStatus,
  type TellSummary,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, HelpStrip, Icon, LoadFailed, PageTabs, PartHeader, Pill, Placeholder, Status } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { NextPart } from "../../parts/NextPart.tsx";
import { checklistLabel } from "../../text/format.ts";
import { accountsPart } from "../overview/overviewParts.ts";
import { AddService, Checklist } from "./checklist/Checklist.tsx";
import { type OpenServiceActions } from "./OpenService.tsx";
import { ScanTab } from "./ScanTab.tsx";
import { useSendTo } from "./SendTo.tsx";
import { guidesNote, scanNote, tellNote, type TabNote } from "./tabLabels.ts";
import { GuidesTab } from "./guides/GuidesTab.tsx";
import { SuggestDialog } from "./checklist/SuggestDialog.tsx";
import { TellContacts } from "./tell/TellContacts.tsx";
import { tellStatus } from "./tell/tellStatus.ts";
import { useChecklistActions } from "./checklist/useChecklistActions.ts";
import styles from "./Accounts.module.css";
import { counted } from "@freeorbit/ui-kit/format";

type Tab = "checklist" | "scan" | "guides" | "contacts";

// Scan comes first, as the move does: the checklist fills from it (decided 2026-11-08).
// Guides sits between Checklist and Tell your contacts, with AI on only (GM-35.1).
const TABS: Tab[] = ["scan", "checklist", "guides", "contacts"];

const CHECKLIST_HELP =
  "Change the email on each service yourself, then mark what you did. Groups, the order, and the task tags are a suggestion: change any of them.";

function defaultTab(status: ScanStatus): Tab {
  return status.phase === "done" && status.services.length > 0 ? "checklist" : "scan";
}

/** Everything the page shows that it does not change itself, read in one poll. */
async function loadAccounts() {
  const [scan, tell, prepare, app] = await Promise.all([
    unwrap(commands.uplinkScanStatus()),
    unwrap(commands.uplinkTellSummary()),
    unwrap(commands.uplinkPrepareStatus()),
    unwrap(commands.appState()),
  ]);
  const [guides, claude] = app.assistantOn
    ? await Promise.all([unwrap(commands.uplinkGuides()), unwrap(commands.claudeState())])
    : [null, null];
  // Suggest categories needs the assistant on and Claude connected (GM-42.2).
  return { scan, tell, fromGmail: prepare.mailFromGmail, guides, canSuggest: Boolean(claude?.connected) };
}

/** `old` when `next` holds the same data, so React skips the redraw. */
function keepIfSame<T>(old: T, next: T): T {
  return JSON.stringify(old) === JSON.stringify(next) ? old : next;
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
  return note.state ? <Status state={note.state}>{note.text}</Status> : <>{note.text}</>;
}

/** The tab row's tabs, each with its note. Guides shows only with the assistant on (GM-35.1). */
function accountTabs(status: ScanStatus | null, guides: GuidesView | null, tellSummary: ReturnType<typeof tellStatus>) {
  const phase = status?.phase ?? "need-archive";
  const services = status?.services ?? [];
  return [
    { id: "scan" as const, label: "Scan", note: <Note note={status ? scanNote(phase, status.done, status.total) : null} /> },
    {
      id: "checklist" as const,
      label: "Checklist",
      note: <Note note={checklistLabel(services) ? { text: checklistLabel(services).trim() } : null} />,
    },
    ...(guides ? [{ id: "guides" as const, label: "Guides", note: <Note note={guidesNote(guides)} /> }] : []),
    { id: "contacts" as const, label: "Tell your contacts", note: <Note note={tellNote(tellSummary)} /> },
  ];
}

/** The end of the tab row: the hidden help's way back, then Send to and Export once there are services. */
function TabActions({
  showHelp,
  hasServices,
  sendTo,
  busy,
  onShowHelp,
  onSuggest,
  onExport,
}: {
  showHelp: boolean;
  hasServices: boolean;
  sendTo: ReactNode;
  busy: boolean;
  onShowHelp: () => void;
  /** Suggest categories, on the checklist with AI on and Claude connected (GM-42.2). */
  onSuggest?: () => void;
  onExport: () => void;
}) {
  return (
    <>
      {/* A hidden help strip comes back from the end of the tab row, as gm-accounts-help-hidden draws it. */}
      {showHelp && (
        <Button variant="text" size="small" onClick={onShowHelp}>
          About this step
        </Button>
      )}
      {hasServices && (
        <>
          {sendTo}
          {onSuggest && (
            <Button size="small" onClick={onSuggest} disabled={busy}>
              <Icon name="assistant" size="small" />
              Suggest categories
            </Button>
          )}
          <Button size="small" onClick={onExport} disabled={busy}>
            <Icon name="export" size="small" />
            Export
          </Button>
        </>
      )}
    </>
  );
}

/** In place of the Scan and Checklist tabs until the scan's state is read: loading, or the failed read (UI-032). */
function ScanUnread({ loadError, onRetry }: { loadError: string | null; onRetry: () => void }) {
  if (loadError) return <LoadFailed title="Could not read the scan" error={loadError} onRetry={onRetry} />;
  return <Placeholder state="loading">Loading the scan…</Placeholder>;
}

/** The empty checklist's words, from the scan's phase (UI-023). */
function emptyChecklist(phase: ScanStatus["phase"]): { title: string; text: string } {
  if (phase === "done") return { title: "No services found", text: "The scan found no services in your mail." };
  const title = "No services yet";
  if (phase === "running" || phase === "paused") return { title, text: "The checklist fills in as the scan goes." };
  return { title, text: "Scan your mail, and the checklist fills in as the scan goes." };
}

/** The checklist tab: its help strip, the nudge to Guides, and the list, or what an empty one says. */
function ChecklistTab({
  status,
  busy,
  actions,
  help,
  nudge,
  toFind,
  onFindGuides,
}: {
  status: ScanStatus;
  busy: boolean;
  actions: ReturnType<typeof useChecklistActions>;
  help: ReturnType<typeof useHiddenHelp>;
  nudge: ReturnType<typeof useHiddenHelp>;
  toFind: number;
  onFindGuides: () => void;
}) {
  const services = status.services;
  const empty = emptyChecklist(status.phase);
  const openActions: OpenServiceActions = {
    setCategory: (organization, categoryId) => void actions.setCategory(organization, categoryId),
    setStatus: (organization, statusId) => void actions.setServiceStatus(organization, statusId),
    split: (organization) => void actions.splitService(organization),
    confirm: (organization) => void actions.confirmSuggestions(organization),
    guideChanged: () => void actions.refresh(),
  };
  return (
    <section className={styles.checklist}>
      {help.hidden === false && (
        <HelpStrip title="About the checklist" hidden={false} onHide={() => void help.set(true)} onShow={() => void help.set(false)}>
          {CHECKLIST_HELP}
          <ChecklistLegend />
        </HelpStrip>
      )}
      {services.length === 0 ? (
        <>
          <Placeholder state="empty" icon="checkCopy" title={empty.title}>
            {empty.text}
          </Placeholder>
          {/* A service can be added by name before the scan finds any (GM-32.1, D-DS-106). */}
          <div>
            <AddService busy={busy} onAdd={actions.addService} />
          </div>
        </>
      ) : (
        <Checklist
          rows={services}
          order={status.order}
          categories={status.categories}
          busy={busy}
          openActions={openActions}
          onMove={(organization, direction) => void actions.moveService(organization, direction)}
          onMoveGroup={(categoryId, direction) => void actions.moveGroup(categoryId, direction)}
          onReset={() => void actions.resetOrder()}
          onAdd={actions.addService}
          onRemove={actions.removeService}
          progressNote={
            toFind > 0 && nudge.hidden === false ? (
              <>
                <span>{counted(toFind, "service has", "services have")} no guide.</span>
                <Button variant="text" size="small" onClick={onFindGuides}>
                  Find guides
                </Button>
                <Button variant="text" size="small" onClick={() => void nudge.set(true)}>
                  Hide
                </Button>
              </>
            ) : undefined
          }
        />
      )}
    </section>
  );
}

// gm-accounts. Four tabs: the scan, the checklist, Guides, and telling contacts, in that order; Guides shows only with the assistant on (GM-13 to GM-20, GM-27, GM-31, GM-32, GM-35).
export function Accounts() {
  const [tab, setTab] = useSavedTab();
  const [status, setStatus] = useState<ScanStatus | null>(null);
  const [tell, setTell] = useState<TellSummary | null>(null);
  const [fromGmail, setFromGmail] = useState(false);
  const [guides, setGuides] = useState<GuidesView | null>(null);
  const [canSuggest, setCanSuggest] = useState(false);
  const [suggesting, setSuggesting] = useState(false);
  const actions = useChecklistActions(setStatus);
  const { busy, error } = actions;
  const sendTo = useSendTo(busy);

  // A read's error stays apart from an action's, so the next read cannot
  // wipe a failed Export's message (ERR-086).
  const { loadError, retry } = useLiveLoad(loadAccounts, pluginJobs(PLUGIN), (next) => {
    // A read that changed nothing keeps the old values, so the 600-row
    // checklist is not redrawn for another job's progress (PERF-011).
    setStatus((old) => keepIfSame(old, next.scan));
    setTell((old) => keepIfSame(old, next.tell));
    setFromGmail(next.fromGmail);
    setGuides((old) => keepIfSame(old, next.guides));
    setCanSuggest(next.canSuggest);
  });
  // With no scan state yet, Scan and Checklist say so instead of guessing (UI-032).
  const unread = !status && (tab === "scan" || tab === "checklist");

  const services = status?.services ?? [];
  const part = accountsPart(services, status?.phase, tell);
  const tellSummary = tellStatus(tell);
  const help = useHiddenHelp(PLUGIN, "accounts.checklist");
  // GM-35.4: the nudge to the Guides tab, hidden for good once the user hides it.
  const nudge = useHiddenHelp(PLUGIN, "accounts.guides-nudge");
  const toFind = guides?.lists.findNew.length ?? 0;

  return (
    <div className={styles.page}>
      <PartHeader
        plugin="Uplink"
        pluginHref={`#/plugins/${PLUGIN}`}
        title="Accounts"
        pill={status && <Pill tone={part.state}>{part.status}</Pill>}
        actions={part.state === "done" && <NextPart to="finish" />}
      />
      <PageTabs
        tabs={accountTabs(status, guides, tellSummary)}
        active={tab}
        onSelect={setTab}
        actions={
          <TabActions
            showHelp={tab === "checklist" && Boolean(help.hidden)}
            hasServices={services.length > 0}
            sendTo={sendTo.buttons}
            busy={busy}
            onShowHelp={() => void help.set(false)}
            onSuggest={canSuggest && tab === "checklist" ? () => setSuggesting(true) : undefined}
            onExport={() => void actions.exportChecklist()}
          />
        }
      />
      {sendTo.line}
      {suggesting && (
        <SuggestDialog
          busy={busy}
          error={error}
          onCancel={() => setSuggesting(false)}
          onSuggest={(organizations) =>
            void actions.suggestCategories(organizations).then((started) => {
              if (started) setSuggesting(false);
            })
          }
        />
      )}
      {actions.saved && (
        <p className={styles.saved} role="status">
          {actions.saved}
        </p>
      )}

      {unread && <ScanUnread loadError={loadError} onRetry={retry} />}

      {tab === "scan" && status && (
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

      {tab === "checklist" && status && (
        <ChecklistTab
          status={status}
          busy={busy}
          actions={actions}
          help={help}
          nudge={nudge}
          toFind={toFind}
          onFindGuides={() => setTab("guides")}
        />
      )}

      {tab === "guides" && guides && <GuidesTab guides={guides} onGuides={setGuides} onChanged={() => void actions.refresh()} />}

      {tab === "contacts" && (
        // The tab's status is the backend's one count of the Tell list (MOD-227), read with the page: a pick's write sets off that read (PERF-066).
        <TellContacts />
      )}

      <ErrorLine text={error} />
      <ErrorLine text={unread ? null : loadError} />
    </div>
  );
}

/** One mark and its words, in its column of the legend. */
function LegendItem({ children, rest }: { children: ReactNode; rest?: boolean }) {
  return <span className={rest ? `${styles.legendItem} ${styles.legendRest}` : styles.legendItem}>{children}</span>;
}

/** What each row mark means, in the help strip, so Hide shows and hides it too (D-DS-149), a row a group (D-DS-162). */
function ChecklistLegend() {
  return (
    <span className={styles.legend}>
      <span className={styles.legendLabel}>Guide</span>
      <LegendItem><Icon name="guideOurs" tone="done" /> ours</LegendItem>
      <LegendItem><Icon name="guideYours" /> yours</LegendItem>
      <LegendItem><Icon name="guideFound" tone="waiting" /> found, not checked</LegendItem>
      <LegendItem><Icon name="guideFlagged" tone="waiting" /> flagged</LegendItem>
      <LegendItem><Icon name="guideNone" tone="muted" /> none</LegendItem>
      <span className={styles.legendLabel}>Category from</span>
      <LegendItem><Icon name="sourceList" tone="done" /> our list</LegendItem>
      <LegendItem><Icon name="sourceMail" tone="muted" /> your mail</LegendItem>
      <LegendItem><Icon name="assistant" tone="waiting" /> the assistant</LegendItem>
      <LegendItem><Icon name="sourceYou" /> you</LegendItem>
      <span />
      <span className={styles.legendLabel}>Task icon</span>
      <LegendItem rest><Icon name="taskUnsubscribe" /> a suggested task that differs from the category&rsquo;s</LegendItem>
    </span>
  );
}
