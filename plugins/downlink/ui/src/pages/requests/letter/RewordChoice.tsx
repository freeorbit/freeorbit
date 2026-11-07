import type { LetterCheck } from "@freeorbit/plugin-client";
import { Button, Icon } from "@freeorbit/ui-kit";

import { checkLine } from "./reword.ts";
import styles from "../Requests.module.css";
import stepStyles from "./Letter.module.css";

/** The check, then "Use this", "Keep mine", and "Use the template" (DR-20). Nothing changes before a choice. */
export function RewordChoice({
  check,
  busy,
  onUse,
  onKeep,
  onTemplate,
}: {
  check: LetterCheck | null;
  busy: boolean;
  onUse: () => void;
  onKeep: () => void;
  onTemplate: () => void;
}) {
  const line = check && checkLine(check);
  return (
    <>
      {line &&
        (line.ok ? (
          <span className={stepStyles.checkOk}>
            <Icon name="done" size="small" />
            {line.text}
          </span>
        ) : (
          <p className={styles.checkMissing} role="alert">
            {line.text} Check it before you send it.
          </p>
        ))}
      <div className={styles.actions}>
        <Button variant="primary" disabled={busy || !check} onClick={onUse}>
          Use this
        </Button>
        <Button disabled={busy} onClick={onKeep}>
          Keep mine
        </Button>
        <Button variant="text" size="small" className={styles.pushRight} disabled={busy} onClick={onTemplate}>
          Use the template
        </Button>
      </div>
    </>
  );
}
