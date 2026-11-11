import { useState } from "react";

import type { RequestView, SentBy } from "@freeorbit/plugin-client";

import { StepHelp } from "../../../parts/StepHelp.tsx";
import { RightsAsk } from "../assistant.tsx";
import { checkLine } from "../letter/reword.ts";
import styles from "../Requests.module.css";
import { SentOn } from "./SentOn.tsx";
import { Ways } from "./Ways.tsx";

/** Send the letter the way the company takes it, then mark it sent. Downlink sends nothing (DR-08). */
export function SendStep({
  view,
  onBack,
  onSent,
}: {
  view: RequestView;
  onBack: () => void;
  onSent: (next: RequestView) => void;
}) {
  // The way the user last used is the way they most likely sent it.
  const [by, setBy] = useState<SentBy>(view.ways[0] ?? "email");
  const name = view.company.name;
  // A letter that lost a line the template needs says so before it goes, whoever changed it (DR-20).
  const check = view.law === null ? null : checkLine(view.check);
  return (
    <div>
      <StepHelp stepId="send" title="About sending">
        {`Downlink never sends anything. Send the letter the way ${name} takes it, then mark it sent so the deadline starts. Keep any receipt or reference they give you.`}
      </StepHelp>
      <RightsAsk id={view.id} step="send" />
      {check && !check.ok && (
        <p className={styles.checkMissing} role="alert">
          {`The letter has changed. ${check.text} Go back to the letter to put it back, or send it as it is.`}
        </p>
      )}
      <Ways view={view} onUsed={setBy} />
      <SentOn view={view} by={by} onBy={setBy} onBack={onBack} onSent={onSent} />
    </div>
  );
}
