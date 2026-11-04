import { commands, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { ErrorLine } from "@freeorbit/ui-kit";

import { today } from "../today.ts";
import styles from "./Requests.module.css";

/** The ticks of the last answer. */
export function lastTicks(view: RequestView): number[] {
  const answer = [...view.events].reverse().find((event) => event.kind === "answered");
  return (answer?.value ?? "").split(",").filter(Boolean).map(Number);
}

/** "What came": the things a full answer has, ticked as they came. A change is kept as a new answer, today (DR-10). */
export function WhatCame({ view, onView }: { view: RequestView; onView: (next: RequestView) => void }) {
  const ticks = lastTicks(view);
  const { busy, error, run } = useAction();

  async function toggle(index: number) {
    const next = ticks.includes(index) ? ticks.filter((tick) => tick !== index) : [...ticks, index];
    await run(async () => {
      onView(
        await unwrap(commands.downlinkMark(view.id, { kind: "answered", on: today(), note: "", value: null, ticks: next }, today())),
      );
    });
  }

  return (
    <div>
      <div className={styles.label}>What came</div>
      <div className={styles.whatCame}>
        {view.answerItems.map((item, index) => (
          <label key={item}>
            <input type="checkbox" checked={ticks.includes(index)} disabled={busy} onChange={() => void toggle(index)} />
            {item}
          </label>
        ))}
      </div>
      <ErrorLine text={error} />
    </div>
  );
}
