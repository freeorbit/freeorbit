import { commands, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Checkbox, ErrorLine } from "@freeorbit/ui-kit";

import { today } from "../../../text/today.ts";
import { ReplyAsk } from "../assistant.tsx";
import styles from "../Requests.module.css";
import stepStyles from "./Wait.module.css";

/** "What came": the things a full answer has, ticked as they came. A change is kept as a new answer, today (DR-10). */
export function WhatCame({ view, onView }: { view: RequestView; onView: (next: RequestView) => void }) {
  // The last answer by date, as the status reads it (MOD-060).
  const ticks = view.lastAnswer?.ticks ?? [];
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
      <div className={stepStyles.whatCameHead}>
        <div className={styles.label}>What came</div>
        <ReplyAsk id={view.id} />
      </div>
      <div className={stepStyles.whatCame}>
        {view.answerItems.map((item, index) => (
          <label key={item}>
            <Checkbox checked={ticks.includes(index)} disabled={busy} onChange={() => void toggle(index)} />
            {item}
          </label>
        ))}
      </div>
      <ErrorLine text={error} />
    </div>
  );
}
