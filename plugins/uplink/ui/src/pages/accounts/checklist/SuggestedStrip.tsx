import { Button, Icon, Panel } from "@freeorbit/ui-kit";

import styles from "./Checklist.module.css";

// gm-accounts-suggested: after a run, how many categories the assistant
// suggested, with Show them, which lists only those services, and Confirm all
// (GM-42.11, D-GM-196).
export function SuggestedStrip({
  count,
  showing,
  busy,
  onShow,
  onConfirmAll,
}: {
  count: number;
  showing: boolean;
  busy: boolean;
  onShow: (on: boolean) => void;
  onConfirmAll: () => void;
}) {
  return (
    <Panel inner className={styles.suggested}>
      <Icon name="assistant" tone="waiting" />
      <span className={styles.suggestedText}>
        {count === 1 ? "1 category" : `${count} categories`} suggested by the assistant, each marked until you confirm it or
        move the service.
      </span>
      <Button variant="text" size="small" onClick={() => onShow(!showing)}>
        {showing ? "Show all" : "Show them"}
      </Button>
      <Button size="small" disabled={busy} onClick={onConfirmAll}>
        Confirm all {count}
      </Button>
    </Panel>
  );
}
