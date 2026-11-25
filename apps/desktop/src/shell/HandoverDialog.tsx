import { Checkbox, ConfirmDialog, ErrorLine, Icon, LoadFailed, Placeholder, rowClass, rowsClass, WindowedList } from "@freeorbit/ui-kit";

import { findPlugin } from "../plugins.ts";
import { fieldsLine, itemDetail, itemName, sendLabel } from "./handoverLines.ts";
import styles from "./HandoverDialog.module.css";
import { useHandoverOffer } from "./useHandoverOffer.ts";

/**
 * app-handover (APP-37). A plugin's page asks for it, and the app shows every
 * item with the fields that go, each with a tick. Nothing goes until Send,
 * and the receiving plugin gets one copy of what is ticked, as it was shown.
 * `from`, `to`, and `kind` come from the page, and core checks the pair
 * before it offers anything. Every name shown comes from core (SEC-050).
 */
export function HandoverDialog() {
  const { request, offer, ticked, busy, error, close, retry, send, toggle } = useHandoverOffer();

  if (!request) return null;
  const count = ticked.size;

  if (!offer) {
    return (
      <ConfirmDialog title="Send a list" tone="primary" busy={busy} confirmDisabled confirmLabel="Send" onConfirm={() => {}} onCancel={close}>
        {error ? (
          <LoadFailed title="Could not load the list" error={error} onRetry={retry} />
        ) : (
          <Placeholder state="loading">Loading the list…</Placeholder>
        )}
      </ConfirmDialog>
    );
  }

  const { fromName, toName, kind } = offer;
  return (
    <ConfirmDialog
      title={`Send ${kind} to ${toName}?`}
      tone="primary"
      busy={busy}
      confirmDisabled={count === 0}
      confirmLabel={sendLabel(count, kind)}
      onConfirm={() => void send()}
      onCancel={close}
      head={
        <div className={styles.icons} aria-hidden="true">
          {findPlugin(offer.from)?.icon}
          <Icon name="next" />
          {findPlugin(offer.to)?.icon}
        </div>
      }
    >
      <p className={styles.lead}>
        {toName} gets a copy of what you tick, once. It cannot read {fromName}, and {fromName} cannot read {toName}.
      </p>
      <div className={styles.head}>
        <span className={styles.label}>What goes</span>
        <span className={styles.muted}>
          {fieldsLine(offer.fields)} · {count} of {offer.items.length} ticked
        </span>
      </div>
      {/* Every row on the checklist, up to 600: only the rows in view are built (PERF-WINDOW). */}
      <WindowedList
        as="ul"
        className={`${rowsClass()} ${styles.rows}`}
        aria-label={`What goes to ${toName}`}
        items={offer.items}
        rowKey={(item) => item.key}
        estimate={44}
        renderRow={(item) => (
          <li>
            <label className={`${rowClass()} ${styles.row}`}>
              <Checkbox checked={ticked.has(item.key)} onChange={() => toggle(item.key)} />
              <span className={styles.grow}>
                <span className={styles.name}>{itemName(item)}</span>
                <span className={styles.detail}>{itemDetail(item, offer.fields)}</span>
              </span>
            </label>
          </li>
        )}
      />
      <p className={styles.note}>
        Only what is shown goes. Nothing else {fromName} keeps is sent, and nothing leaves this computer.
      </p>
      <ErrorLine text={error} />
    </ConfirmDialog>
  );
}
