import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  GUIDE_ACTION,
  onAssistantSaved,
  openAssistantPanel,
  openWebAddress,
  SENDER_ACTION,
  type FoundService,
  type ServiceGuide as Loaded,
  unwrap,
  useAction,
  useAssistantActions,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, Guide, GuideNote, GuideSources } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import type { EditMode } from "./GuideEditor.tsx";

import styles from "./ServiceGuide.module.css";

const EXPLAIN_LABEL = "Explain why it was flagged";

/** Open a guide link. openWebAddress lets only http and https leave the app. */
function openLink(address: string) {
  void openWebAddress(address);
}

/** The facts, on one line with the domains and addresses seen in this archive (GM-16). */
export function WhyLine({ row, facts }: { row: FoundService; facts: string }) {
  const [all, setAll] = useState(false);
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
      <div className={styles.why}>
        <strong>Why it is on your list</strong>
        <span>You added this. There is no mail behind it.</span>
      </div>
    );
  }
  const seen = [...row.domains, ...row.addresses];
  const shown = all ? seen : seen.slice(0, 1);
  const more = seen.length - shown.length;
  return (
    <div className={styles.why}>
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
        </span>
      )}
      {canExplain && (
        <Button disabled={busy} onClick={explain}>
          {EXPLAIN_LABEL}
        </Button>
      )}
      <ErrorLine text={error} />
    </div>
  );
}

export interface GuideState {
  loaded: Loaded | null;
  viewingOurs: boolean;
  error: string | null;
  busy: boolean;
  setViewingOurs: (on: boolean) => void;
  /** Clear, or "Use our guide". */
  clear: () => Promise<void>;
  /** The editor saved. */
  saved: (guide: Loaded) => void;
}

/** The guide on the open service. Leaving the service forgets View and every collapse. */
export function useServiceGuide(row: FoundService, onChanged: () => void): GuideState {
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [viewingOurs, setViewingOurs] = useState(false);
  const { busy, error, setError, run } = useAction();

  useEffect(() => {
    let gone = false;
    setViewingOurs(false);
    setError(null);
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
  }, [row.organization, row.guide, setError]);

  // The panel saved a proposal as this service's guide (GM-29).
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

  async function clear() {
    await run(async () => {
      setLoaded(await unwrap(commands.uplinkClearGuide(row.organization)));
      setViewingOurs(false);
      onChanged();
    });
  }

  function saved(guide: Loaded) {
    setLoaded(guide);
    setViewingOurs(false);
    setError(null);
    onChanged();
  }

  const current = loaded?.organization === row.organization ? loaded : null;
  return { loaded: current, viewingOurs, error, busy, setViewingOurs, clear, saved };
}

/** Edit, Use our guide, or Clear, on the right of the detail header. */
export function GuideActions({ state, onEdit }: { state: GuideState; onEdit?: (mode: EditMode) => void }) {
  const { loaded, viewingOurs, busy } = state;
  if (!loaded || viewingOurs) return null;
  const own = loaded.own;
  const ours = loaded.shipped.length > 0;
  if (!own) {
    if (!ours) return null;
    return (
      <span className={styles.actions}>
        <button type="button" className={styles.action} disabled={!onEdit || busy} onClick={() => onEdit?.("sections")}>
          Edit guide
        </button>
      </span>
    );
  }
  return (
    <span className={styles.actions}>
      {own.kind === "note" && (
        <button type="button" className={styles.action} disabled={!onEdit || busy} onClick={() => onEdit?.("sections")}>
          Use sections
        </button>
      )}
      <button
        type="button"
        className={styles.action}
        disabled={!onEdit || busy}
        onClick={() => onEdit?.(own.kind === "note" ? "note" : "sections")}
      >
        Edit
      </button>
      <button type="button" className={styles.action} disabled={busy} onClick={() => void state.clear()}>
        {ours ? "Use our guide" : "Clear"}
      </button>
    </span>
  );
}

/** Find or Check, with the panel's topic ended when the user leaves the row (GM-29). */
function useProposalAsk(organization: string) {
  const canAsk = useAssistantActions(PLUGIN).includes(GUIDE_ACTION);
  const { busy, error, run } = useAction();
  useEffect(() => {
    if (!canAsk) return;
    return () => void commands.clearAssistantTopic(PLUGIN);
  }, [canAsk, organization]);

  const start = () =>
    void run(async () => {
      await unwrap(commands.startAssistantProposal(PLUGIN, GUIDE_ACTION, organization));
      openAssistantPanel();
    });
  const button = (label: string) =>
    canAsk ? (
      <>
        <Button className={styles.small} disabled={busy} onClick={start}>
          {label}
        </Button>
        <ErrorLine text={error} />
      </>
    ) : null;
  return { find: button("Find a guide"), check: button("Check for newer steps") };
}

/** Our guide, theirs, their note, or the gap (GM-16, GM-31, APP-24). */
export function GuideView({
  state,
  organization,
  onEdit,
}: {
  state: GuideState;
  organization: string;
  onEdit?: (mode: EditMode) => void;
}) {
  const { loaded, viewingOurs, busy, error } = state;
  const ask = useProposalAsk(organization);
  if (error) {
    return <ErrorLine text={error} className={styles.error} />;
  }
  if (!loaded) return null;
  const own = loaded.own;
  const ours = loaded.shipped.length > 0;
  return (
    <div className={styles.guide}>
      {own && loaded.oursUpdated && (
        <div className={styles.updated} role="status">
          <span>Our guide was updated. {viewingOurs ? "You are seeing ours." : "You are seeing yours."}</span>
          <Button className={styles.small} onClick={() => state.setViewingOurs(!viewingOurs)} disabled={busy}>
            {viewingOurs ? "Back to yours" : "View"}
          </Button>
          <Button className={styles.small} onClick={() => void state.clear()} disabled={busy}>
            Use our guide
          </Button>
        </div>
      )}
      {own && !viewingOurs ? (
        own.kind === "note" ? (
          <>
            <GuideNote key={organization} note={own.note} />
            {ask.check}
            <p className={styles.mine}>
              {ours
                ? "This note is yours. It stays on this computer. Use our guide brings ours back."
                : "We have no guide, so this note is yours. It stays on this computer. Use sections replaces it. Clear removes it."}
            </p>
          </>
        ) : (
          <>
            <Guide
              key={organization}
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
        <Guide
          key={`${organization}:ours`}
          sections={loaded.shipped}
          onOpenLink={openLink}
          stepsAction={ask.check}
          footer={<GuideSources sources={loaded.shippedSources} checked={loaded.checked} onOpen={openLink} />}
        />
      ) : (
        <div className={styles.none}>
          <strong>No guide yet</strong>
          <span>Write the steps as you go, so they are here next time. They stay on this computer.</span>
          <span>
            <Button className={styles.small} onClick={() => onEdit?.("sections")} disabled={!onEdit || busy}>
              Write a guide
            </Button>
            {ask.find}
          </span>
        </div>
      )}
    </div>
  );
}
