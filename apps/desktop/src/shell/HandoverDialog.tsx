import { useEffect, useRef, useState } from "react";

import {
  commands,
  errorText,
  notifyHandoverSent,
  onOpenHandover,
  unwrap,
  type HandoverOffer,
  type HandoverRequest,
} from "@freeorbit/plugin-client";
import { today } from "@freeorbit/plugin-client/today";
import { ConfirmDialog, ErrorLine, Icon } from "@freeorbit/ui-kit";

import { findPlugin } from "../plugins.ts";
import { approvedItems, fieldsLine, itemDetail, itemName, sendLabel, startTicked } from "./handoverLines.ts";
import styles from "./HandoverDialog.module.css";

/**
 * app-handover (APP-37). A plugin's page asks for it, and the app shows every
 * item with the fields that go, each with a tick. Nothing goes until Send,
 * and the receiving plugin gets one copy of what is ticked, as it was shown.
 * `from`, `to`, and `kind` come from the page, and core checks the pair
 * before it offers anything. Every name shown comes from core (SEC-050).
 */
export function HandoverDialog() {
  const [request, setRequest] = useState<HandoverRequest | null>(null);
  const [offer, setOffer] = useState<HandoverOffer | null>(null);
  const [ticked, setTicked] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // Each open gets a number, so a late reply for an earlier open is dropped (ERR-016).
  const opened = useRef(0);

  useEffect(
    () =>
      onOpenHandover((next) => {
        const at = ++opened.current;
        setRequest(next);
        setOffer(null);
        setError(null);
        unwrap(commands.handoverOffer(next.from, next.to, next.kind)).then(
          (loaded) => {
            if (at !== opened.current) return;
            setOffer(loaded);
            setTicked(startTicked(loaded));
          },
          (err: unknown) => {
            if (at === opened.current) setError(errorText(err));
          },
        );
      }),
    [],
  );

  if (!request) return null;
  const close = () => {
    opened.current++;
    setRequest(null);
  };
  const count = ticked.length;

  async function send() {
    if (!offer) return;
    setBusy(true);
    setError(null);
    try {
      const day = today();
      const sent = await unwrap(
        commands.handoverSend(offer.from, offer.to, offer.kind, approvedItems(offer, ticked), day),
      );
      notifyHandoverSent({ from: offer.from, to: offer.to, toName: offer.toName, kind: offer.kind, sent: sent.sent, day });
      close();
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  const toggle = (key: string) =>
    setTicked(ticked.includes(key) ? ticked.filter((one) => one !== key) : [...ticked, key]);

  if (!offer) {
    return (
      <ConfirmDialog title="Send a list" tone="primary" busy={busy} confirmDisabled confirmLabel="Send" onConfirm={() => {}} onCancel={close}>
        {error ? <ErrorLine text={error} /> : <p className={styles.lead}>Loading the list…</p>}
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
      <ul className={styles.rows} aria-label={`What goes to ${toName}`}>
        {offer.items.map((item) => (
          <li key={item.key}>
            <label className={styles.row}>
              <input type="checkbox" checked={ticked.includes(item.key)} onChange={() => toggle(item.key)} />
              <span className={styles.grow}>
                <span className={styles.name}>{itemName(item)}</span>
                <span className={styles.detail}>{itemDetail(item, offer.fields)}</span>
              </span>
            </label>
          </li>
        ))}
      </ul>
      <p className={styles.note}>
        Only what is shown goes. Nothing else {fromName} keeps is sent, and nothing leaves this computer.
      </p>
      <ErrorLine text={error} />
    </ConfirmDialog>
  );
}
