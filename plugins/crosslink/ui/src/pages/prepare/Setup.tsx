import { useEffect, useState } from "react";

import { commands, type CrosslinkGuide, type CrosslinkPrepare, errorText, unwrap, type useAction } from "@freeorbit/plugin-client";
import { Button, Guide, GuideSources, type GuideSectionItem, Placeholder, Status } from "@freeorbit/ui-kit";

import { openLink } from "../../parts/openLink.ts";
import { StepHelp } from "../../parts/StepHelp.tsx";
import { doneOn } from "../../text/lines.ts";
import { today } from "../../text/today.ts";
import styles from "./StepPane.module.css";

type Action = ReturnType<typeof useAction>;

function sections(guide: CrosslinkGuide): GuideSectionItem[] {
  return guide.sections.map((s): GuideSectionItem => {
    const steps = s.steps ?? [];
    return {
      heading: s.heading,
      body: steps.length ? { form: "steps", steps } : { form: "paragraph", text: s.text ?? "" },
      links: s.links ?? [],
    };
  });
}

/**
 * Set it up (pw-prepare-setup): the manager's guide, then Mark set up.
 * Crosslink cannot check it, and never keeps the main password (PW-04).
 */
export function Setup({ prepare, action, onChoose, onDone }: { prepare: CrosslinkPrepare; action: Action; onChoose: () => void; onDone: () => void }) {
  const managerId = prepare.choice.managerId;
  const [guide, setGuide] = useState<CrosslinkGuide | null>(null);
  const [guideError, setGuideError] = useState<string | null>(null);

  useEffect(() => {
    if (!managerId) return;
    let gone = false;
    unwrap(commands.crosslinkSetupGuide(managerId)).then(
      (found) => !gone && setGuide(found),
      (err: unknown) => !gone && setGuideError(errorText(err)),
    );
    return () => {
      gone = true;
    };
  }, [managerId]);

  if (!managerId || !prepare.managerName) {
    return (
      <div className={styles.pane}>
        <div className={styles.head}>
          <h2 className={styles.title}>Set it up</h2>
        </div>
        <Placeholder state="empty" icon="passwords" title="Choose a manager first">
          <Button onClick={onChoose}>Choose a manager</Button>
        </Placeholder>
      </div>
    );
  }
  const setUpOn = prepare.choice.setUpOn;
  const mark = (day: string | null) =>
    void action.run(async () => {
      await unwrap(commands.crosslinkMarkSetUp(day));
      if (day) onDone();
    });

  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Set up {prepare.managerName}</h2>
        {setUpOn ? <Status state="done">{doneOn(setUpOn)}</Status> : <Status state="waiting">Waiting on you</Status>}
      </div>
      <StepHelp stepId="prepare.setup" title="About this step">
        Crosslink cannot see your manager, so you mark this step done. Your main password is the one you must not lose, and Crosslink does not keep it.
      </StepHelp>
      {guide ? (
        <Guide
          key={guide.id}
          sections={sections(guide)}
          onOpenLink={openLink}
          footer={<GuideSources sources={guide.sources} checked={guide.checked} onOpen={openLink} />}
        />
      ) : guideError ? (
        <Placeholder state="failed" title="Could not read the guide">{guideError}</Placeholder>
      ) : (
        <Placeholder state="loading">Reading the guide…</Placeholder>
      )}
      <div className={styles.row}>
        {setUpOn ? (
          <Button disabled={action.busy} onClick={() => mark(null)}>
            Not set up yet
          </Button>
        ) : (
          <Button variant="primary" disabled={action.busy} onClick={() => mark(today())}>
            Mark set up
          </Button>
        )}
      </div>
    </div>
  );
}
