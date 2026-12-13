import { lazy, Suspense, type ReactNode, useEffect, useMemo, useState } from "react";

import { commands, errorText, type GuidePick, type GuidesView, openSettings, type RunView, SETTINGS, unwrap, useAction, useHiddenHelp, useLive } from "@freeorbit/plugin-client";
import { ErrorLine, HelpStrip, Segmented } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../../plugin.ts";
import { FetchDialog } from "./FetchDialog.tsx";
import { categoryOptions, Filters, FindNew } from "./FindNew.tsx";
import { NoClaude } from "./NoClaude.tsx";
import { Review } from "./Review.tsx";
import { RunPanel, RunSummary } from "./RunPanel.tsx";
import { checkRow, findRow } from "./guidesText.ts";
import { byService, type ReviewService } from "./reviewRows.ts";
import text from "../accountsText.module.css";
import styles from "./Guides.module.css";

// The Shipping list, in a developer build only (GM-41.14, D-GM-136): an
// everyday bundle drops the import, so none of its code or text ships.
const ShipView = __DEV_CATALOG__ ? lazy(() => import("../guide/ship/ShipView.tsx")) : null;

type View = "find" | "check" | "review" | "ship";

const HELP =
  "Claude looks up the steps for the services you tick. It gets each service's name, its web domains, its category, and the tasks, never your mail. It picks the pages it reads, and pages can be wrong, so every guide it finds is marked Not checked until you check it. It costs money on your Claude account.";


/**
 * The tab's actions: `act` runs a command and hands down the view it returns,
 * and `startRun` starts a Find new or Check existing run (ERR-068).
 */
function useGuidesAction(onGuides: (next: GuidesView) => void, onChanged: () => void) {
  const action = useAction();
  const act = (command: () => Promise<GuidesView>) =>
    void action.run(async () => {
      onGuides(await command());
      onChanged();
    });
  const startRun = (kind: "find" | "check", cap: number, done: () => void) =>
    void action.run(async () => {
      const next = await unwrap(kind === "check" ? commands.uplinkCheckGuides(cap) : commands.uplinkFetchGuides(cap));
      onGuides(next);
      done();
    });
  return { ...action, act, startRun };
}

/** Whether Claude is connected, null until it is read. */
function useClaudeConnected(onError: (message: string) => void): boolean | null {
  const [connected, setConnected] = useState<boolean | null>(null);
  // Connecting Claude is in the app's settings, so it changes there.
  useLive(() => unwrap(commands.claudeState()), SETTINGS, {
    onData: (claude) => setConnected(claude.connected),
    onError: (err) => onError(errorText(err)),
  });
  return connected;
}

/** Whether the latest run is going or its summary waits, and on which view it shows. */
function runPlace(last: GuidesView["run"]): { going: boolean; ended: boolean; runsOn: View } {
  const going = last?.state === "running";
  // The summary stays until the user goes back from it, also across opens (ERR-069).
  const ended = !!last && !going && !last.seen;
  // A run shows on the view that started it: Find new or Check existing.
  return { going, ended, runsOn: last?.kind === "check" ? "check" : "find" };
}

/** Each list's search and category, on the view row (D-DS-053). Find new and
 * Check existing keep their own, so switching back finds a list as it was
 * left, and neither gets a category only the other lists (ERR-081, D-GM-173). */
function useGuidesFilters(view: View) {
  const [filters, setFilters] = useState<Record<"find" | "check", { search: string; category: string }>>({
    find: { search: "", category: "" },
    check: { search: "", category: "" },
  });
  const list = view === "check" ? "check" : "find";
  const set = (field: "search" | "category") => (value: string) =>
    setFilters((all) => ({ ...all, [list]: { ...all[list], [field]: value } }));
  return { ...filters[list], onSearch: set("search"), onCategory: set("category") };
}

/** The Ship view's count in a developer build, refetched with the guides;
 * null in an everyday one, which has no Ship view (D-GM-156). */
function useShipCount(guides: GuidesView): [number | null, (count: number) => void] {
  const [count, setCount] = useState<number | null>(null);
  useEffect(() => {
    if (!__DEV_CATALOG__) return;
    let live = true;
    void import("../guide/ship/shipCount.ts")
      .then((module) => module.shipCount())
      .then((next) => live && setCount(next))
      .catch(() => live && setCount(0));
    return () => {
      live = false;
    };
  }, [guides]);
  return [count, setCount];
}

/** Where the tab opens: Find new while it lists any, then Review, then Check existing (GM-35.3). */
function firstView(view: GuidesView): View {
  if (view.lists.findNew.length > 0) return "find";
  return view.lists.review.length > 0 ? "review" : "check";
}

// gm-guides-find, -check, -run, -done, -cap, -refused, -review, -no-claude.
// The Guides tab: Find new, Check existing, and Review (GM-35 to GM-40).
// Accounts reads the Guides view and hands it down, so the page holds one
// copy, refetched on change (ERR-068). `onGuides` takes a view an action
// returned.
export function GuidesTab({
  guides,
  onGuides,
  onChanged,
}: {
  guides: GuidesView;
  onGuides: (next: GuidesView) => void;
  onChanged: () => void;
}) {
  const [view, setView] = useState<View>(() => firstView(guides));
  const [asking, setAsking] = useState<null | "find" | "check">(null);
  const { search, category, onSearch, onCategory } = useGuidesFilters(view);
  const { busy, error, setError, act, startRun } = useGuidesAction(onGuides, onChanged);
  const help = useHiddenHelp(PLUGIN, "accounts.guides");
  const connected = useClaudeConnected(setError);
  const [shipCount, setShipCount] = useShipCount(guides);
  // Mapped once a read, so FindNew's row memos hit across renders (PERF-059).
  const findRows = useMemo(() => guides.lists.findNew.map(findRow), [guides.lists.findNew]);
  const checkRows = useMemo(() => guides.check.map(checkRow), [guides.check]);
  // One row a service (D-GM-224), grouped once for the count and the list.
  const reviewServices = useMemo(() => byService(guides.lists.review), [guides.lists.review]);

  if (connected === null) return <ErrorLine text={error} />;
  const { lists, check, run: last } = guides;
  const { going, ended, runsOn } = runPlace(last);
  // The run's panel or summary takes this view's place (MOD-248).
  const runShown = runsOn === view && (going || ended);
  const helpStrip = <GuidesHelp help={help} />;
  const listRows = view === "find" ? findRows : view === "check" ? checkRows : null;
  const filters =
    listRows && !runShown ? (
      <Filters
        count={listRows.length}
        search={search}
        onSearch={onSearch}
        categories={categoryOptions(listRows)}
        category={category}
        onCategory={onCategory}
      />
    ) : null;

  // Without Claude nothing is picked, so only key services are listed (D-GM-236).
  if (!connected) return <NoClaude help={helpStrip} rows={lists.findNew.filter((row) => row.key)} />;

  return (
    <section className={styles.tab}>
      {helpStrip}
      <ViewSwitch
        counts={{ find: lists.keyToFind, check: check.length, review: reviewServices.length, ship: shipCount }}
        view={view}
        onView={setView}
        tools={filters}
      />
      {runShown && last && (
        <LastRun
          run={last}
          going={going}
          busy={busy}
          newGuides={lists.review.filter((row) => row.run === last.id).length}
          act={act}
          onReview={() => setView("review")}
        />
      )}
      {(view === "find" || view === "check") && !runShown && (
        <TickList
          view={view}
          rows={view === "check" ? checkRows : findRows}
          guides={guides}
          busy={busy || (view === "check" && going)}
          act={act}
          onFetch={() => setAsking(view)}
          search={search}
          category={category}
        />
      )}
      {view === "review" && <ReviewView services={reviewServices} busy={busy} act={act} />}
      {view === "ship" && <ShipPane onCount={setShipCount} />}
      {asking && (
        <FetchDialog
          kind={asking}
          rows={asking === "check" ? checkRows : findRows}
          capCents={lists.capCents}
          capRange={{ min: lists.minCapCents, max: lists.maxCapCents }}
          busy={busy}
          error={error}
          onCancel={() => setAsking(null)}
          onFetch={(cap) => startRun(asking, cap, () => setAsking(null))}
        />
      )}
      {!asking && <ErrorLine text={error} />}
    </section>
  );
}

/** Find new's or Check existing's tickable list (GM-36, GM-39). */
function TickList({
  view,
  rows,
  guides,
  busy,
  act,
  onFetch,
  search,
  category,
}: {
  view: "find" | "check";
  rows: Parameters<typeof FindNew>[0]["rows"];
  guides: GuidesView;
  busy: boolean;
  act: (action: () => Promise<GuidesView>) => void;
  onFetch: () => void;
  search: string;
  category: string;
}) {
  if (view === "check") {
    // gm-guides-check: guides older than 12 months, or flagged (GM-39).
    return (
      <FindNew
        kind="check"
        rows={rows}
        capCents={guides.lists.capCents}
        withGuide={0}
        firstOpen={false}
        busy={busy}
        onTick={(ticks) => act(() => unwrap(commands.uplinkSetGuideCheckTicks(ticks)))}
        onFetch={onFetch}
        search={search}
        category={category}
      />
    );
  }
  return (
    <FindNew
      rows={rows}
      capCents={guides.lists.capCents}
      withGuide={guides.lists.withGuide}
      firstOpen={!guides.run}
      busy={busy}
      onTick={(ticks) => act(() => unwrap(commands.uplinkSetGuideTicks(ticks)))}
      onAskDelete={(organization, on) => act(() => unwrap(commands.uplinkAskGuideDeleteAccount(organization, on)))}
      taskPicks={guides.lists.taskPicks}
      onPickTask={(task, on) => act(() => unwrap(commands.uplinkPickGuideTask(task, on)))}
      onFetch={onFetch}
      search={search}
      category={category}
    />
  );
}

/** The tab's help strip, until the user hides it. */
function GuidesHelp({ help }: { help: ReturnType<typeof useHiddenHelp> }) {
  if (help.hidden !== false) return null;
  return (
    <HelpStrip
      title="About finding guides"
      hidden={false}
      onHide={() => void help.set(true)}
      onShow={() => void help.set(false)}
    >
      {HELP}
    </HelpStrip>
  );
}

/** Review, with its actions as commands (GM-40). */
function ReviewView({
  services,
  busy,
  act,
}: {
  services: ReviewService[];
  busy: boolean;
  act: (action: () => Promise<GuidesView>) => void;
}) {
  return (
    <Review
      services={services}
      busy={busy}
      onMarkChecked={(picks: GuidePick[]) => act(() => unwrap(commands.uplinkMarkGuidesChecked(picks)))}
      onDiscard={(picks: GuidePick[]) => act(() => unwrap(commands.uplinkDiscardFoundGuides(picks)))}
      onEdited={() => act(() => unwrap(commands.uplinkGuides()))}
    />
  );
}

/** The Shipping list, in a developer build only (GM-41.14). */
function ShipPane({ onCount }: { onCount: (count: number) => void }) {
  if (!ShipView) return null;
  return (
    <Suspense fallback={null}>
      <ShipView onCount={onCount} />
    </Suspense>
  );
}

/** Find new, Check existing, or Review, each with its count. */
function ViewSwitch({
  counts,
  view,
  onView,
  tools,
}: {
  /** Ship's is null outside a developer build, which has no Ship view. */
  counts: Record<Exclude<View, "ship">, number> & { ship: number | null };
  view: View;
  onView: (next: View) => void;
  /** Find new's and Check existing's search and category, at the row's end. */
  tools: ReactNode;
}) {
  return (
    <div className={styles.views}>
      <Segmented
        label="Guides view"
        options={[
          { value: "find", label: `Find new · ${counts.find}` },
          { value: "check", label: `Check existing · ${counts.check}` },
          { value: "review", label: `Review · ${counts.review}` },
          // An everyday bundle drops this, words and all (D-GM-136).
          ...(__DEV_CATALOG__ && counts.ship !== null ? [{ value: "ship" as const, label: `Ship · ${counts.ship}` }] : []),
        ]}
        value={view}
        onChange={onView}
      />
      {view === "review" && <span className={text.muted}>Review is a list, not a gate: these guides already show on their services.</span>}
      {tools && <div className={styles.viewTools}>{tools}</div>}
    </div>
  );
}

/** The latest run on the view that started it: its progress while it goes, then its summary. */
function LastRun({
  run,
  going,
  busy,
  newGuides,
  act,
  onReview,
}: {
  run: RunView;
  going: boolean;
  busy: boolean;
  newGuides: number;
  act: (action: () => Promise<GuidesView>) => void;
  onReview: () => void;
}) {
  if (going) return <RunPanel run={run} busy={busy} onStop={() => act(() => unwrap(commands.uplinkStopGuides()))} />;
  return (
    <RunSummary
      run={run}
      newGuides={newGuides}
      onReview={() => {
        act(() => unwrap(commands.uplinkGuidesRunSeen(run.id)));
        onReview();
      }}
      onSettings={() => openSettings("assistant")}
      onBack={() => act(() => unwrap(commands.uplinkGuidesRunSeen(run.id)))}
    />
  );
}
