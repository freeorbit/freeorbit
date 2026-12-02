import { useRef, useState } from "react";

import { commands, type Details, type RequestView, unwrap, useAction, useAfterPause } from "@freeorbit/plugin-client";
import { Button, ErrorLine, FormRow, Panel, TextField } from "@freeorbit/ui-kit";

import { today } from "../../../text/today.ts";
import styles from "../Requests.module.css";
import stepStyles from "./Letter.module.css";

/** How long typing pauses before the details are kept. */
const SAVE_PAUSE_MS = 500;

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
  useAfterPause(details, SAVE_PAUSE_MS, (value) => {
    const same = (Object.keys(value) as (keyof Details)[]).every((key) => value[key] === saved.current[key]);
    if (same) return;
    saved.current = value;
    void run(async () => onSaved(await unwrap(commands.downlinkSetDetails(view.id, value, today()))));
  });

  function field(key: keyof Details, label: string, placeholder: string, note?: string) {
    const id = `letter-${key}`;
    return (
      <FormRow label={label} htmlFor={id} note={note} stack>
        <TextField
          id={id}
          className={styles.input}
          value={details[key]}
          placeholder={placeholder}
          onChange={(event) => setDetails({ ...details, [key]: event.target.value })}
        />
      </FormRow>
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
