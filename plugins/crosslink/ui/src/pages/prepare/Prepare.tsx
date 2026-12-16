import { useState } from "react";

import {
  commands,
  type CrosslinkOffer,
  type CrosslinkOverview,
  type CrosslinkSource,
  pluginData,
  pluginHref,
  unwrap,
  useAction,
  useJourneyLive,
} from "@freeorbit/plugin-client";
import { ErrorLine, LoadFailed, PartHeader, PartLayout, type PartStep, Placeholder, Status } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { type PrepareStepId, prepareStepViews, stateTag } from "../../text/lines.ts";
import { Codes } from "./Codes.tsx";
import { Manager } from "./Manager.tsx";
import { Setup } from "./Setup.tsx";
import { Sources } from "./Sources.tsx";
import styles from "./Prepare.module.css";

type StepId = PrepareStepId;

/** What the page reads: the shipped offer, the overview's Prepare, and the sources. */
type View = { offer: CrosslinkOffer; overview: CrosslinkOverview; sources: CrosslinkSource[] };

const TITLES: Record<StepId, string> = {
  sources: "Where your sign-ins are",
  manager: "Choose a manager",
  setup: "Set it up",
  codes: "Where codes go",
};

/** Prepare's steps as its frames draw them, from the rule the overview shares (MOD-436). */
function steps({ overview, sources }: View, typedOwn: string | null): PartStep<StepId>[] {
  return prepareStepViews(overview.prepare, sources.length).map(({ id, done, ready }): PartStep<StepId> => {
    if (done) return { id, title: TITLES[id], note: done, state: "done" };
    if (id === "sources") return { id, title: TITLES[id], note: "None yet", state: "progress" };
    if (id === "manager" && typedOwn) return { id, title: TITLES[id], note: `${typedOwn}, not used yet`, state: "progress" };
    if (id === "setup") return { id, title: TITLES[id], ...(ready ? { note: "Waiting on you", state: "waiting" } : { note: "Needs a manager", state: "none" }) };
    return { id, title: TITLES[id], ...(ready ? { note: "Not picked yet", state: "progress" } : { note: "Not started", state: "none" }) };
  });
}

function headerStatus(view: View) {
  const { text, state } = stateTag(view.overview.prepare.state);
  return <Status state={state}>{text}</Status>;
}

// pw-prepare-sources, pw-prepare-manager, pw-prepare-manager-own,
// pw-prepare-setup, and pw-prepare-codes: Prepare's steps (PW-02, PW-03,
// PW-04, PW-11). The page works with the assistant off.
export function Prepare() {
  // The step the user opened, once they have.
  const [picked, setPicked] = useState<StepId | null>(null);
  // A manager name typed for One I already use, not yet used (pw-prepare-manager-own).
  const [typedOwn, setTypedOwn] = useState<string | null>(null);
  const action = useAction();

  // The journey starts once, outside the live read, so its write is not a change the page reads again (PERF-109).
  const { view, error: loadError, retry } = useJourneyLive(
    () => unwrap(commands.crosslinkStartJourney()),
    async (): Promise<View> => {
      const [offer, overview, sources] = await Promise.all([
        unwrap(commands.crosslinkOffer()),
        unwrap(commands.crosslinkOverview()),
        unwrap(commands.crosslinkSources()),
      ]);
      return { offer, overview, sources };
    },
    pluginData(PLUGIN),
  );

  const openStep = (next: StepId) => setPicked(next);

  const partSteps = view ? steps(view, typedOwn) : [];
  // The step Prepare opens on, fixed at the first read so a tick does not move the page; set while
  // rendering, so no frame draws another step first (ERR-111).
  const [opening, setOpening] = useState<StepId | null>(null);
  if (view && opening === null) setOpening(view.overview.prepare.next ?? "sources");
  const step = picked ?? opening ?? "sources";
  // A removed codes source can take the codes step away while it is open.
  const shown = partSteps.some((s) => s.id === step) ? step : "sources";

  return (
    <div className={styles.page}>
      <PartHeader
        plugin="Crosslink"
        pluginHref={pluginHref(PLUGIN)}
        title="Prepare"
        pill={view && headerStatus(view)}
        lead="Say where your sign-ins are, pick a manager and an authenticator, and set them up. Open any step."
      />
      {!view && loadError ? (
        <LoadFailed title="Could not read Prepare" error={loadError} onRetry={retry} />
      ) : !view ? (
        <Placeholder state="loading">Reading Prepare…</Placeholder>
      ) : (
        <PartLayout steps={partSteps} open={shown} onOpen={openStep}>
          {shown === "sources" && <Sources view={view} action={action} />}
          {shown === "manager" && (
            <Manager
              offer={view.offer}
              choice={view.overview.prepare.choice}
              action={action}
              onTyped={setTypedOwn}
              onUsed={() => openStep("setup")}
            />
          )}
          {shown === "setup" && (
            <Setup prepare={view.overview.prepare} action={action} onChoose={() => openStep("manager")} onDone={() => view.overview.prepare.needsCodes && openStep("codes")} />
          )}
          {shown === "codes" && <Codes view={view} action={action} />}
          <ErrorLine text={action.error} className={styles.error} />
          {view && <ErrorLine text={loadError} className={styles.error} />}
        </PartLayout>
      )}
    </div>
  );
}

export type { View as PrepareView };
