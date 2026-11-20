import { useEffect, useRef, useState } from "react";

import { commands, type Details, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Panel, TextField } from "@freeorbit/ui-kit";

import { today } from "../../../text/today.ts";
import styles from "../Requests.module.css";
import stepStyles from "./Letter.module.css";

/**
 * What the company needs to find the user: name, the address they use with
 * them, and an optional reference. Kept per company, and the details used with
 * another company are offered, not filled (DR-07).
 */
export function DetailsForm({ view, onSaved }: { view: RequestView; onSaved: (saved: RequestView) => void }) {
  const [details, setDetails] = useState<Details>(view.details);
  const saved = useRef(view.details);
  const { busy, error, run } = useAction();
  const name = view.company.name;

  // Keep the details shortly after typing stops, so the letter fills in as you go.
  useEffect(() => {
    const same = (Object.keys(details) as (keyof Details)[]).every((key) => details[key] === saved.current[key]);
    if (same) return;
    const wait = setTimeout(() => {
      saved.current = details;
      void run(async () => onSaved(await unwrap(commands.downlinkSetDetails(view.id, details, today()))));
    }, 500);
    return () => clearTimeout(wait);
  }, [details]);

  function field(key: keyof Details, label: string, placeholder: string, note?: string) {
    const id = `letter-${key}`;
    return (
      <div className={styles.formRow}>
        <label htmlFor={id} className={styles.formLabel}>
          {label}:
        </label>
        <div className={styles.formField}>
          <TextField
            id={id}
            className={styles.input}
            value={details[key]}
            placeholder={placeholder}
            onChange={(event) => setDetails({ ...details, [key]: event.target.value })}
          />
          {note && <p className={styles.muted}>{note}</p>}
        </div>
      </div>
    );
  }

  const offer = view.offer;
  return (
    <div className={styles.form}>
      {offer && (
        <Panel inner className={stepStyles.offer}>
          <span className={styles.grow}>
            Use your details from {offer.company}: {[offer.name, offer.account].filter(Boolean).join(", ")}
          </span>
          <Button size="small" disabled={busy} onClick={() => setDetails({ ...details, name: offer.name, account: offer.account })}>
            Use them
          </Button>
        </Panel>
      )}
      {field("name", "Your name", "Your full name")}
      {field("account", "Address you use with them", `The email or account ${name} knows you by`)}
      {field("reference", "Reference", "Optional, such as a customer number", `Add only what ${name} already has.`)}
      <ErrorLine text={error} />
    </div>
  );
}
