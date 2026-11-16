import { useState } from "react";

import {
  commands,
  errorText,
  unwrap,
  useAction,
  useHiddenHelp,
  usePolled,
  type GuidePick,
  type GuidesView,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, HelpStrip, Panel, Segmented, Status } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../../plugin.ts";
import { FetchDialog } from "./FetchDialog.tsx";
import { FindNew } from "./FindNew.tsx";
import { Review } from "./Review.tsx";
import { RunPanel, RunSummary } from "./RunPanel.tsx";
import { TASK_LABELS, checkRow, findRow, services } from "./guidesText.ts";
import styles from "./Guides.module.css";

type View = "find" | "check" | "review";

const HELP =
  "Claude looks up the steps for the services you tick. It gets each service's name, its web domains, and the tasks, never your mail. It picks the pages it reads, and pages can be wrong, so every guide it finds is marked Not checked until you check it. It costs money on your Claude account.";

async function load() {
  const [view, claude] = await Promise.all([unwrap(commands.uplinkGuides()), unwrap(commands.claudeState())]);
  return { view, connected: claude.connected };
}

/** Where the tab opens: Find new while it lists any, then Review, then Check existing (GM-35.3). */
function firstView(view: GuidesView): View {
  if (view.lists.findNew.length > 0) return "find";
  return view.lists.review.length > 0 ? "review" : "check";
}

// gm-guides-find, -check, -run, -done, -cap, -refused, -review, -no-claude.
// The Guides tab: Find new, Check existing, and Review (GM-35 to GM-40).
export function GuidesTab({ onChanged }: { onChanged: () => void }) {
  const [data, setData] = useState<{
    view: GuidesView;
    connected: boolean;
  } | null>(null);
  const [view, setView] = useState<View | null>(null);
  const [asking, setAsking] = useState<null | "find" | "check">(null);
  const { busy, error, setError, run } = useAction();
  const help = useHiddenHelp(PLUGIN, "accounts.guides");

  usePolled(load, (last) => (last?.view.run?.state === "running" ? 1000 : 5000), {
    onData: (next) => {
      setData(next);
      setView((before) => before ?? firstView(next.view));
    },
    onError: (err) => setError(errorText(err)),
  });

  const act = (action: () => Promise<GuidesView>) =>
    void run(async () => {
      const next = await action();
      setData((before) => (before ? { ...before, view: next } : before));
      onChanged();
    });

  if (!data || !view) return <ErrorLine text={error} />;
  const { lists, check, run: last } = data.view;
  const going = last?.state === "running";
  // The summary stays until the user goes back from it, also across opens (ERR-069).
  const ended = last && !going && !last.seen;
  // A run shows on the view that started it: Find new or Check existing.
  const runsOn: View = last?.kind === "check" ? "check" : "find";
  const findRows = lists.findNew.map(findRow);
  const checkRows = check.map(checkRow);

  const helpStrip = help.hidden === false && (
    <HelpStrip
      title="About finding guides"
      hidden={false}
      onHide={() => void help.set(true)}
      onShow={() => void help.set(false)}
    >
      {HELP}
    </HelpStrip>
  );

  if (!data.connected) {
    // gm-guides-no-claude: says so, with Settings, and lists the services with no ticks (GM-35.7).
    return (
      <section className={styles.tab}>
        {helpStrip}
        <Panel className={styles.panel}>
          <Status state="none">
            <span className={styles.strong}>Claude is not connected</span>
          </Status>
          <p className={styles.secondary}>
            Finding guides in bulk uses Claude and its web search. Connect Claude with your API key in Settings, under
            Assistant. Until then you can write a guide yourself on any service, or use Find a guide one at a time with
            the model you have.
          </p>
          <div className={styles.buttons}>
            <Button variant="primary" onClick={() => (window.location.hash = "#/settings")}>
              Open Settings
            </Button>
          </div>
        </Panel>
        <p className={styles.label}>{services(lists.findNew.length)} have no guide</p>
        <Panel className={styles.listPanel}>
          <div className={styles.scroll}>
            {lists.findNew.map((row) => (
              <div key={row.organization} className={styles.row}>
                <span>
                  <span className={styles.strong}>{row.name}</span> <span className={styles.muted}>{row.category}</span>
                </span>
                <span className={styles.why}>{row.tasks.map((task) => TASK_LABELS[task] ?? task).join(", ")}</span>
              </div>
            ))}
          </div>
        </Panel>
      </section>
    );
  }

  return (
    <section className={styles.tab}>
      {helpStrip}
      <div className={styles.views}>
        <Segmented
          label="Guides view"
          options={[
            { value: "find", label: `Find new · ${lists.findNew.length}` },
            { value: "check", label: `Check existing · ${check.length}` },
            { value: "review", label: `Review · ${lists.review.length}` },
          ]}
          value={view}
          onChange={setView}
        />
        {view === "review" && <span className={styles.muted}>Review is a list, not a gate: these guides already show on their services.</span>}
      </div>
      {view === runsOn && going && last && (
        <RunPanel run={last} busy={busy} onStop={() => act(() => unwrap(commands.uplinkStopGuides()))} />
      )}
      {view === runsOn && !going && ended && last && (
        <RunSummary
          run={last}
          newGuides={lists.review.filter((row) => row.run === last.id).length}
          onReview={() => {
            act(() => unwrap(commands.uplinkGuidesRunSeen(last.id)));
            setView("review");
          }}
          onSettings={() => (window.location.hash = "#/settings")}
          onBack={() => act(() => unwrap(commands.uplinkGuidesRunSeen(last.id)))}
        />
      )}
      {view === "find" && !(runsOn === "find" && (going || ended)) && (
        <FindNew
          rows={findRows}
          capCents={lists.capCents}
          withGuide={lists.withGuide}
          firstOpen={!last}
          busy={busy}
          onTick={(ticks) => act(() => unwrap(commands.uplinkSetGuideTicks(ticks)))}
          onAskDelete={(organization, on) => act(() => unwrap(commands.uplinkAskGuideDeleteAccount(organization, on)))}
          onFetch={() => setAsking("find")}
        />
      )}
      {view === "check" && !(runsOn === "check" && (going || ended)) && (
        // gm-guides-check: guides older than 12 months, or flagged (GM-39).
        <FindNew
          kind="check"
          rows={checkRows}
          capCents={lists.capCents}
          withGuide={0}
          firstOpen={false}
          busy={busy || going}
          onTick={(ticks) => act(() => unwrap(commands.uplinkSetGuideCheckTicks(ticks)))}
          onFetch={() => setAsking("check")}
        />
      )}
      {view === "review" && (
        <Review
          rows={lists.review}
          busy={busy}
          onMarkChecked={(picks: GuidePick[]) => act(() => unwrap(commands.uplinkMarkGuidesChecked(picks)))}
          onDiscard={(picks: GuidePick[]) => act(() => unwrap(commands.uplinkDiscardFoundGuides(picks)))}
          onEdited={() => act(() => unwrap(commands.uplinkGuides()))}
        />
      )}
      {asking && (
        <FetchDialog
          kind={asking}
          rows={asking === "check" ? checkRows : findRows}
          capCents={lists.capCents}
          busy={busy}
          error={error}
          onCancel={() => setAsking(null)}
          onFetch={(cap) =>
            void run(async () => {
              const next = await unwrap(
                asking === "check" ? commands.uplinkCheckGuides(cap) : commands.uplinkFetchGuides(cap),
              );
              setData((before) => (before ? { ...before, view: next } : before));
              setAsking(null);
            })
          }
        />
      )}
      {!asking && <ErrorLine text={error} />}
    </section>
  );
}
