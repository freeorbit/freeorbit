import { useEffect, useState } from "react";

import { onHandoverSent, openHandover, useHandoverTargets, type HandoverDone } from "@freeorbit/plugin-client";
import { Button, Icon, Inset } from "@freeorbit/ui-kit";
import { shortDate } from "@freeorbit/ui-kit/format";

import { PLUGIN } from "../../plugin.ts";
import styles from "./Accounts.module.css";

/**
 * Send to Downlink (GM-33, APP-37): a button for each plugin that takes the
 * services, shown only while it is installed and on, and the line once a
 * hand-over went (app-handover-sent).
 */
export function useSendTo(busy: boolean) {
  const targets = useHandoverTargets(PLUGIN).filter((target) => target.kind === "services");
  const [sent, setSent] = useState<HandoverDone | null>(null);
  useEffect(
    () =>
      onHandoverSent((done) => {
        if (done.from === PLUGIN) setSent(done);
      }),
    [],
  );
  const buttons = targets.map((target) => (
    <Button
      key={target.to}
      size="small"
      disabled={busy}
      onClick={() => {
        setSent(null);
        openHandover({ from: PLUGIN, to: target.to, kind: target.kind });
      }}
    >
      <Icon name="forward" size="small" />
      Send to {target.toName}
    </Button>
  ));
  return { buttons, line: sent && <SentLine sent={sent} /> };
}

/** What went, once the user approved. The checklist is unchanged. */
function SentLine({ sent }: { sent: HandoverDone }) {
  const what = `${sent.sent} ${sent.sent === 1 ? "service" : "services"}`;
  return (
    <Inset className={styles.sentLine} role="status">
      <Icon name="done" />
      <span className={styles.sentTitle}>
        Sent {what} to {sent.toName}
      </span>
      <span className={styles.sentDetail}>
        {shortDate(sent.day)} · names and domains only. {sent.toName} shows which were new.
      </span>
      <Button
        size="small"
        onClick={() => {
          window.location.hash = `#/plugins/${sent.to}`;
        }}
      >
        Open {sent.toName}
      </Button>
    </Inset>
  );
}
