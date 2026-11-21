import { lazy, Suspense, useState, type ReactNode } from "react";

import { commands, unwrap, type GuideTab } from "@freeorbit/plugin-client";
import { Button, Guide, GuideNote, GuideSources } from "@freeorbit/ui-kit";
import { shortDate } from "@freeorbit/ui-kit/format";

import { FlagButton, FlagMark } from "./Flag.tsx";
import { FoundGuide, GuideSwitch } from "./FoundGuide.tsx";
import { hasSwitch, opensOn, type Shown } from "./foundView.ts";
import type { EditMode } from "./GuideEditor.tsx";
import { openLink } from "./openLink.ts";
import type { GuideState } from "./ServiceGuide.tsx";

import styles from "./ServiceGuide.module.css";

// Add to shipped catalog on my own side-panel guide, in a developer build only
// (GM-41.19, D-GM-136): an everyday bundle drops the import.
const ShipButton = __DEV_CATALOG__ ? lazy(() => import("./ship/ShipButton.tsx")) : null;

/** One tab: ours, theirs, their note, our sources' gap, or no guide (GM-16, GM-31, APP-24). */
export function TabGuide({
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
  const switcher = shown && hasSwitch(tab) && <Switcher tab={tab} shown={shown} onShow={setShown} />;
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
        <OwnGuide
          own={own}
          ours={ours}
          check={ask.check}
          ship={
            ShipButton && (
              <Suspense fallback={null}>
                <ShipButton organization={organization} name={name} task={tab.id} />
              </Suspense>
            )
          }
        />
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
      ) : (
        <NoGuide
          notCovered={tab.ours === "not-covered"}
          help={help}
          busy={busy}
          find={ask.find}
          onWrite={onEdit && (() => onEdit("sections"))}
        />
      )}
    </div>
  );
}

// gm-accounts-found-mine: which guide is shown, with the switch beside it,
// and a found guide not checked yet named under Mine (GM-38.4).
function Switcher({ tab, shown, onShow }: { tab: GuideTab; shown: Shown; onShow: (next: Shown) => void }) {
  return (
    <>
      <div className={styles.switchRow}>
        <span className={styles.switchTitle}>
          {shown === "mine" ? "Your own guide" : shown === "ours" ? "Our guide" : "Found by the assistant"}
        </span>
        <GuideSwitch tab={tab} shown={shown} onShow={onShow} />
      </div>
      {shown === "mine" && tab.found && !tab.found.checked && (
        <p className={styles.mine}>A guide found on {shortDate(tab.found.found)} is here too, not checked yet. Yours is shown first.</p>
      )}
    </>
  );
}

/** The user's own note or sections, with what Clear or Use our guide would do. */
function OwnGuide({
  own,
  ours,
  check,
  ship,
}: {
  own: NonNullable<GuideTab["own"]>;
  ours: boolean;
  check: ReactNode;
  /** Add to shipped catalog, in a developer build only. */
  ship: ReactNode;
}) {
  if (own.kind === "note") {
    return (
      <>
        <GuideNote note={own.note} />
        {check}
        <p className={styles.mine}>
          {ours
            ? "This note is yours. It stays on this computer. Use our guide brings ours back."
            : "This note is yours. It stays on this computer. Use sections replaces it. Clear removes it."}
        </p>
      </>
    );
  }
  return (
    <>
      <Guide
        sections={own.sections}
        onOpenLink={openLink}
        stepsAction={check}
        footer={<GuideSources title="Sources for the first version" sources={own.sources ?? []} onOpen={openLink} action={ship || undefined} />}
      />
      <p className={styles.mine}>
        {ours
          ? "This guide is yours. It stays on this computer. Use our guide brings ours back."
          : "This guide is yours. It stays on this computer. Clear removes it."}
      </p>
    </>
  );
}

/** No guide to show: our sources do not cover the task, or there is none yet (GM-16, APP-24). */
function NoGuide({
  notCovered,
  help,
  busy,
  find,
  onWrite,
}: {
  notCovered: boolean;
  help: string | null;
  busy: boolean;
  find: ReactNode;
  /** Write my own, when the page can open the editor. */
  onWrite?: () => void;
}) {
  if (notCovered) {
    return (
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
          <Button size="small" onClick={() => onWrite?.()} disabled={!onWrite || busy}>
            Write my own
          </Button>
          {find}
        </span>
      </div>
    );
  }
  return (
    <div className={styles.none}>
      <strong>No guide yet</strong>
      <span>Write the steps as you go, so they are here next time. They stay on this computer.</span>
      <span className={styles.buttons}>
        <Button size="small" onClick={() => onWrite?.()} disabled={!onWrite || busy}>
          Write a guide
        </Button>
        {find}
      </span>
    </div>
  );
}
