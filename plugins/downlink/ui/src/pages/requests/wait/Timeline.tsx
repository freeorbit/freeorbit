import { commands, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine } from "@freeorbit/ui-kit";

import { today } from "../../../text/today.ts";
import { nextStep, timeline } from "./progressLines.ts";
import styles from "./Timeline.module.css";

/**
 * Whether Undo is offered: the last change is not a close or reopen, which have
 * their own buttons, and not an undo, since Undo takes back one change (DR-10).
 */
export function undoable(view: RequestView): boolean {
  const last = [...view.events].sort((a, b) => b.id - a.id)[0];
  return last != null && !["closed", "reopened", "undone"].includes(last.kind);
}

/** A request's progress: a filled dot for each thing that happened, then a hollow dot for what comes next. */
export function Timeline({ view, onView }: { view: RequestView; onView?: (next: RequestView) => void }) {
  const next = nextStep(view, today());
  const { busy, error, run } = useAction();
  return (
    <>
      <ol className={styles.timeline} aria-label="Progress">
        {timeline(view).map((item, index) => (
          <li key={index}>
            {item.when && <span className={styles.when}>{item.when}</span>}
            <span className={styles.what}>{item.what}</span>
          </li>
        ))}
        <li className={next.late ? `${styles.next} ${styles.late}` : styles.next}>
          <span className={styles.what}>{next.what}</span>
        </li>
      </ol>
      {onView && undoable(view) && (
        <div>
          <Button variant="text" disabled={busy} onClick={() => void run(async () => onView(await unwrap(commands.downlinkUndo(view.id, today()))))}>
            Undo the last change
          </Button>
          <ErrorLine text={error} />
        </div>
      )}
    </>
  );
}
