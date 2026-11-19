import { useEffect, useState, type ReactNode } from "react";

import {
  commands,
  errorText,
  GUIDE_ACTION,
  onAssistantSaved,
  openAssistantPanel,
  openMailDraft,
  openWebAddress,
  SENDER_ACTION,
  type FoundService,
  type GuideTab,
  type MailUnsubscribe,
  type ServiceGuide as Loaded,
  unwrap,
  useAction,
  useAssistantActions,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, Guide, GuideNote, GuideSources, GuideTabs, Icon, Inset, Status } from "@freeorbit/ui-kit";
import { shortDate } from "@freeorbit/ui-kit/format";

import { PLUGIN } from "../../../plugin.ts";
import { fromMailView, linkParts } from "./fromMail.ts";
import type { EditMode } from "./GuideEditor.tsx";
import { FlagButton, FlagMark } from "./Flag.tsx";
import { FoundGuide, GuideSwitch } from "./FoundGuide.tsx";
import { hasSwitch, opensOn, type Shown } from "./foundView.ts";

import styles from "./ServiceGuide.module.css";

const EXPLAIN_LABEL = "Explain why it was flagged";

/** Open a guide link: https in the browser, mailto as a draft the user sends. The guide draws any other address as text (D-APP-058). */
export function openLink(address: string) {
  if (address.toLowerCase().startsWith("mailto:")) void openMailDraft(address);
  else void openWebAddress(address);
}

/**
 * The unsubscribe link from the user's own newest mail that has one (GM-16).
 * A web link opens in the browser; a mailto opens a draft the user sends.
 */
function FromMail({
  name,
  mail,
  busy,
  onWrite,
}: {
  name: string;
  mail: MailUnsubscribe;
  busy: boolean;
  /** Write my own, when the tab has no guide of ours or the user's yet. */
  onWrite?: () => void;
}) {
  const parts = linkParts(mail.link);
  const web = parts.web;
  const open = () => void (web ? openWebAddress(mail.link) : openMailDraft(mail.link));
  return (
    <div className={styles.fromMail}>
      <strong>From your mail</strong>
      <span>
        Your latest mail from {name} with an unsubscribe link came on {shortDate(mail.date)}.
      </span>
      {/* The whole address, its host in bold, so the user sees where it goes (SEC-052). */}
      <span className={styles.mailLink}>
        {parts.before}
        <strong>{parts.host}</strong>
        {parts.after}
      </span>
      {/* Off the service's site, marked as the assistant marks a link (GM-16.17, D-GM-110). */}
      {mail.offSite && (
        <span>
          <Status state="waiting">Not a domain from your mail</Status>
        </span>
      )}
      <span className={styles.mailActions}>
        <Button size="small" variant="primary" onClick={open} disabled={busy}>
          <Icon name="external" />
          Unsubscribe
        </Button>
        {onWrite && (
          <Button size="small" onClick={onWrite} disabled={busy}>
            Write my own
          </Button>
        )}
      </span>
      <span className={styles.mine}>
        {web ? "It opens in your browser." : "It opens a draft in your mail app, for you to send."} The link came from your own
        mail, stays on this computer, and is not in an export.
      </span>
    </div>
  );
}

/** The facts, on one line with the domains and addresses seen in this archive (GM-16). */
export function WhyLine({ row, facts }: { row: FoundService; facts: string }) {
  const [all, setAll] = useState(false);
  // The list leaves out each row's hosts and addresses; the open row asks
  // for its own (PERF-005).
  const [seen, setSeen] = useState<string[]>([]);
  useEffect(() => {
    if (row.added) return;
    let gone = false;
    void unwrap(commands.uplinkServiceSeen(row.organization)).then(
      (values) => !gone && setSeen(values),
      () => undefined,
    );
    return () => {
      gone = true;
    };
  }, [row.organization, row.added]);
  const { busy, error, run } = useAction();
  const canExplain = useAssistantActions(PLUGIN).includes(SENDER_ACTION) && !row.added;
  // The panel's topic ends when the user leaves this row (GM-28).
  useEffect(() => {
    if (!canExplain) return;
    return () => void commands.clearAssistantTopic(PLUGIN);
  }, [canExplain, row.organization]);

  const explain = () =>
    void run(async () => {
      await unwrap(commands.askAssistantAbout(PLUGIN, SENDER_ACTION, row.organization, EXPLAIN_LABEL));
      openAssistantPanel();
    });

  if (row.added) {
    return (
      <Inset className={styles.why}>
        <strong>Why it is on your list</strong>
        <span>You added this. There is no mail behind it.</span>
      </Inset>
    );
  }
  const shown = all ? seen : seen.slice(0, 1);
  const more = seen.length - shown.length;
  return (
    <Inset className={styles.why}>
      <strong>Why it is on your list</strong>
      <span className={styles.facts}>{facts}</span>
      {seen.length > 0 && (
        <span className={styles.chips}>
          {shown.map((value) => (
            <span key={value} className={styles.chip}>
              {value}
            </span>
          ))}
          {more > 0 && (
            <button
              type="button"
              className={`${styles.chip} ${styles.more}`}
              aria-label={`Show ${more} more`}
              onClick={() => setAll(true)}
            >
              +{more}
            </button>
          )}
          {/* An open list folds back to the first one (37n). */}
          {all && seen.length > 1 && (
            <button type="button" className={`${styles.chip} ${styles.more}`} onClick={() => setAll(false)}>
              Show fewer
            </button>
          )}
        </span>
      )}
      {canExplain && (
        <Button disabled={busy} onClick={explain}>
          {EXPLAIN_LABEL}
        </Button>
      )}
      <ErrorLine text={error} />
    </Inset>
  );
}

export interface GuideState {
  loaded: Loaded | null;
  /** The tab on screen. */
  tab: GuideTab | null;
  viewingOurs: boolean;
  error: string | null;
  busy: boolean;
  setTab: (id: string) => void;
  setViewingOurs: (on: boolean) => void;
  /** Clear, or "Use our guide", on the tab on screen. */
  clear: () => Promise<void>;
  /** Add a task of the user's own, and open it to write. Resolves to whether one was added. */
  addTask: (name: string) => Promise<boolean>;
  /** The editor saved, renamed, or removed. */
  saved: (guide: Loaded) => void;
}

/**
 * The guide on the open service (GM-16, GM-31, GM-34). It opens on the
 * suggested tab. Leaving the service forgets the tab, View, and every collapse.
 */
export function useServiceGuide(row: FoundService, onChanged: () => void): GuideState {
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [tabId, setTabId] = useState<string | null>(null);
  const [viewingOurs, setViewingOurs] = useState(false);
  const { busy, error, setError, run } = useAction();

  // A new service starts on its suggested tab, with View off.
  useEffect(() => {
    setViewingOurs(false);
    setTabId(null);
    setError(null);
  }, [row.organization, setError]);

  // One load per service, guide, or category, since a category move can change
  // the suggestion. A late answer for a service the user left is dropped (ERR-018).
  useEffect(() => {
    let gone = false;
    void unwrap(commands.uplinkServiceGuide(row.organization))
      .then((guide) => {
        if (!gone) setLoaded(guide);
      })
      .catch((err: unknown) => {
        if (!gone) setError(errorText(err));
      });
    return () => {
      gone = true;
    };
  }, [row.organization, row.guide, row.categoryId, setError]);

  // The panel saved a proposal as one tab's guide (GM-29).
  useEffect(
    () =>
      onAssistantSaved(() => {
        void unwrap(commands.uplinkServiceGuide(row.organization)).then((guide) => {
          setLoaded(guide);
          setViewingOurs(false);
          onChanged();
        }, setError);
      }),
    [row.organization, onChanged, setError],
  );

  const current = loaded?.organization === row.organization ? loaded : null;
  const activeId = current?.tabs.some((t) => t.id === tabId) ? tabId : (current?.opens ?? null);
  const tab = current?.tabs.find((t) => t.id === activeId) ?? null;

  async function clear() {
    if (!tab) return;
    await run(async () => {
      setLoaded(await unwrap(commands.uplinkClearGuide(row.organization, tab.id)));
      setViewingOurs(false);
      onChanged();
    });
  }

  async function addTask(name: string): Promise<boolean> {
    let added = false;
    await run(async () => {
      const before = current?.tabs.length ?? 0;
      const guide = await unwrap(commands.uplinkAddTask(row.organization, name));
      setLoaded(guide);
      if (guide.tabs.length > before) {
        setTabId(guide.tabs[guide.tabs.length - 1]?.id ?? null);
        added = true;
      }
    });
    return added;
  }

  function saved(guide: Loaded) {
    setLoaded(guide);
    setViewingOurs(false);
    setError(null);
    onChanged();
  }

  return {
    loaded: current,
    tab,
    viewingOurs,
    error,
    busy,
    setTab: (id) => {
      setTabId(id);
      setViewingOurs(false);
      setError(null);
    },
    setViewingOurs,
    clear,
    addTask,
    saved,
  };
}

/** The task tabs above the guide, opening on the suggested one (GM-16, GM-34). */
export function TaskTabs({ state, onAdded, children }: { state: GuideState; onAdded: () => void; children: ReactNode }) {
  const { loaded, tab, busy } = state;
  if (!loaded || !tab) return <>{children}</>;
  return (
    <GuideTabs
      tabs={loaded.tabs.map((t) => ({ id: t.id, label: t.label, suggested: t.suggested }))}
      active={tab.id}
      busy={busy}
      onSelect={state.setTab}
      onAdd={(name) =>
        void state.addTask(name).then((added) => {
          if (added) onAdded();
        })
      }
    >
      {children}
    </GuideTabs>
  );
}

/** Edit, Use our guide, or Clear, on the right of the detail header, for the tab on screen. */
export function GuideActions({ state, onEdit }: { state: GuideState; onEdit?: (mode: EditMode) => void }) {
  const { loaded, tab, viewingOurs, busy } = state;
  if (!tab || viewingOurs) return null;
  const own = tab.own;
  // Every tab of a service we have a guide for, a task our sources do not
  // cover included; a service with no guide offers Write my own instead (D-GM-116).
  const ours = loaded?.tabs.some((each) => each.ours === "covered") ?? false;
  if (!own) {
    if (!ours) return null;
    return (
      <span className={styles.actions}>
        <Button variant="text" size="small" disabled={!onEdit || busy} onClick={() => onEdit?.("sections")}>
          <Icon name="edit" size="small" />
          Edit guide
        </Button>
      </span>
    );
  }
  return (
    <span className={styles.actions}>
      {own.kind === "note" && (
        <Button variant="text" size="small" disabled={!onEdit || busy} onClick={() => onEdit?.("sections")}>
          Use sections
        </Button>
      )}
      <Button variant="text" size="small" disabled={!onEdit || busy} onClick={() => onEdit?.(own.kind === "note" ? "note" : "sections")}>
        <Icon name="edit" size="small" />
        Edit
      </Button>
      <Button variant="text" size="small" disabled={busy} onClick={() => void state.clear()}>
        {ours ? "Use our guide" : "Clear"}
      </Button>
    </span>
  );
}

/** "Our guide was updated", above the task tabs, when the tab on screen holds the user's own guide (GM-31). */
export function UpdatedNote({ state }: { state: GuideState }) {
  const { tab, viewingOurs, busy } = state;
  if (!tab?.own || !tab.oursUpdated) return null;
  return (
    <div className={styles.updated} role="status">
      <span>
        Our {tab.label} guide was updated. {viewingOurs ? "You are seeing ours." : "You are seeing yours."}
      </span>
      <Button size="small" onClick={() => state.setViewingOurs(!viewingOurs)} disabled={busy}>
        {viewingOurs ? "Back to yours" : "View"}
      </Button>
      <Button size="small" onClick={() => void state.clear()} disabled={busy}>
        Use our guide
      </Button>
    </div>
  );
}

/** Find or Check for the tab on screen, with the panel's topic ended when the user leaves the row (GM-29). */
function useProposalAsk(organization: string, tab: string | null) {
  const canAsk = useAssistantActions(PLUGIN).includes(GUIDE_ACTION);
  const { busy, error, run } = useAction();
  useEffect(() => {
    if (!canAsk) return;
    return () => void commands.clearAssistantTopic(PLUGIN);
  }, [canAsk, organization]);

  const start = () =>
    void run(async () => {
      if (!tab) return;
      const subject = await commands.uplinkGuideSubject(organization, tab);
      await unwrap(commands.startAssistantProposal(PLUGIN, GUIDE_ACTION, subject));
      openAssistantPanel();
    });
  const button = (label: string) =>
    canAsk ? (
      <>
        <Button size="small" disabled={busy} onClick={start}>
          {label}
        </Button>
        <ErrorLine text={error} />
      </>
    ) : null;
  return { find: button("Find a guide"), check: button("Check for newer steps") };
}

/**
 * Every tab's guide, with only the one on screen shown, so a collapse stays
 * while the user moves between tabs and is forgotten when they leave (GM-16).
 */
export function GuideView({
  state,
  organization,
  name,
  onEdit,
}: {
  state: GuideState;
  organization: string;
  /** The service's name, as the row shows it. */
  name: string;
  onEdit?: (mode: EditMode) => void;
}) {
  const { loaded, tab, error } = state;
  // One Find and Check for the service, about the tab on screen (ERR-020).
  const ask = useProposalAsk(organization, tab?.id ?? null);
  // A failed load replaces the guide; a failed Clear or Add a task shows above
  // it, and the guide stays (ERR-022).
  if (!loaded || !tab) return error ? <ErrorLine text={error} className={styles.error} /> : null;
  return (
    <>
      {error && <ErrorLine text={error} className={styles.error} />}
      {loaded.tabs.map((each) => (
        <div key={`${organization}:${each.id}`} hidden={each.id !== tab.id}>
          {each.id === "unsubscribe" && loaded.fromMail ? (
            <>
              <FromMail
                name={name}
                mail={loaded.fromMail}
                busy={state.busy}
                onWrite={fromMailView(each).offerWrite ? () => onEdit?.("sections") : undefined}
              />
              {/* The link stands in for "no guide"; a guide of ours or the user's shows under it (GM-16). */}
              {fromMailView(each).showGuide && (
                <TabGuide state={state} tab={each} name={name} help={loaded.help ?? null} ask={ask} onEdit={onEdit} />
              )}
            </>
          ) : (
            <TabGuide state={state} tab={each} name={name} help={loaded.help ?? null} ask={ask} onEdit={onEdit} />
          )}
        </div>
      ))}
    </>
  );
}

/** One tab: ours, theirs, their note, our sources' gap, or no guide (GM-16, GM-31, APP-24). */
function TabGuide({
  state,
  tab,
  name,
  help,
  ask,
  onEdit,
}: {
  state: GuideState;
  tab: GuideTab;
  /** The service's name, for the found guide's dialogs. */
  name: string;
  help: string | null;
  ask: { find: ReactNode; check: ReactNode };
  onEdit?: (mode: EditMode) => void;
}) {
  const { viewingOurs, busy } = state;
  const own = tab.own;
  const ours = tab.ours === "covered";
  const [shown, setShown] = useState<Shown | null>(() => opensOn(tab));
  const organization = state.loaded?.organization ?? "";
  const reload = () => void unwrap(commands.uplinkServiceGuide(organization)).then(state.saved);
  const viewing = (viewingOurs && state.tab?.id === tab.id) || (shown === "ours" && !!tab.found);
  // gm-accounts-found-mine: which guide is shown, with the switch beside it,
  // and a found guide not checked yet named under Mine (GM-38.4).
  const switcher = shown && hasSwitch(tab) && (
    <>
      <div className={styles.switchRow}>
        <span className={styles.switchTitle}>
          {shown === "mine" ? "Your own guide" : shown === "ours" ? "Our guide" : "Found by the assistant"}
        </span>
        <GuideSwitch tab={tab} shown={shown} onShow={setShown} />
      </div>
      {shown === "mine" && tab.found && !tab.found.checked && (
        <p className={styles.mine}>A guide found on {shortDate(tab.found.found)} is here too, not checked yet. Yours is shown first.</p>
      )}
    </>
  );
  if (tab.found && shown === "found") {
    return (
      <div className={styles.guide}>
        {switcher}
        <FoundGuide organization={state.loaded?.organization ?? ""} name={name} tab={tab} onOpenLink={openLink} onChanged={state.saved} />
      </div>
    );
  }
  return (
    <div className={styles.guide}>
      {tab.found && switcher}
      {own && !viewing ? (
        own.kind === "note" ? (
          <>
            <GuideNote note={own.note} />
            {ask.check}
            <p className={styles.mine}>
              {ours
                ? "This note is yours. It stays on this computer. Use our guide brings ours back."
                : "This note is yours. It stays on this computer. Use sections replaces it. Clear removes it."}
            </p>
          </>
        ) : (
          <>
            <Guide
              sections={own.sections}
              onOpenLink={openLink}
              stepsAction={ask.check}
              footer={<GuideSources title="Sources for the first version" sources={own.sources ?? []} onOpen={openLink} />}
            />
            <p className={styles.mine}>
              {ours
                ? "This guide is yours. It stays on this computer. Use our guide brings ours back."
                : "This guide is yours. It stays on this computer. Clear removes it."}
            </p>
          </>
        )
      ) : ours ? (
        <>
          <FlagMark organization={organization} tab={tab} which="ours" onChanged={reload} />
          <Guide
            sections={tab.shipped}
            onOpenLink={openLink}
            stepsAction={ask.check}
            footer={
              <GuideSources
                sources={tab.shippedSources}
                checked={tab.checked}
                onOpen={openLink}
                action={<FlagButton organization={organization} name={name} tab={tab} which="ours" onChanged={reload} />}
              />
            }
          />
        </>
      ) : tab.ours === "not-covered" ? (
        <div className={styles.none}>
          <strong>Our sources do not cover this</strong>
          <span>
            The pages our guide came from say nothing about this task. Check your settings on the service, or write your own steps
            for this tab.
          </span>
          <span className={styles.buttons}>
            {help && (
              <Button size="small" onClick={() => openLink(help)}>
                Help on the service
              </Button>
            )}
            <Button size="small" onClick={() => onEdit?.("sections")} disabled={!onEdit || busy}>
              Write my own
            </Button>
            {ask.find}
          </span>
        </div>
      ) : (
        <div className={styles.none}>
          <strong>No guide yet</strong>
          <span>Write the steps as you go, so they are here next time. They stay on this computer.</span>
          <span className={styles.buttons}>
            <Button size="small" onClick={() => onEdit?.("sections")} disabled={!onEdit || busy}>
              Write a guide
            </Button>
            {ask.find}
          </span>
        </div>
      )}
    </div>
  );
}
