import { useEffect, useState } from "react";

import type { CountryChoice, Residence } from "@freeorbit/plugin-client";
import { Button, ErrorLine, FormRow, Icon, Panel, Select } from "@freeorbit/ui-kit";

import { StepHelp } from "../../parts/StepHelp.tsx";
import { readPick } from "../../text/countries.ts";
import styles from "./Prepare.module.css";

/** The Where you live step: country, state where it has one, and what follows (DR-02). */
export function WhereYouLive({
  choices,
  residence,
  busy,
  error,
  onSave,
  onPicked,
}: {
  choices: CountryChoice[] | null;
  residence: Residence | null;
  busy: boolean;
  error: string | null;
  onSave: (country: string, state: string | null) => void;
  /** A country picked and not yet saved: whether its law is covered, or null for none picked. */
  onPicked: (picked: "covered" | "uncovered" | null) => void;
}) {
  const [country, setCountry] = useState("");
  const [state, setState] = useState("");

  // Start from what was saved, so a later change starts from there.
  useEffect(() => {
    if (!residence) return;
    setCountry(residence.country);
    setState(residence.state ?? "");
  }, [residence]);

  const pick = readPick(choices ?? [], country, state);
  const place = pick.choice;
  const saved = residence !== null && residence.country === country && (residence.state ?? "") === (pick.state?.code ?? "");
  const regulator = pick.state?.regulator ?? place?.regulator ?? null;

  // Leaving the step drops an unsaved pick, so it no longer counts.
  useEffect(() => {
    onPicked(place === null ? null : place.law ? "covered" : "uncovered");
    return () => onPicked(null);
  }, [place, onPicked]);

  return (
    <section>
      <h2 className={styles.title}>Where you live</h2>
      <StepHelp stepId="residence" title="About where you live">
        The law that protects you depends on where you live. It sets what you can ask for, how long a company has to
        answer, and who takes a complaint. Whether it reaches a company outside Europe is for that company to answer,
        not Downlink.
      </StepHelp>

      <div className={styles.form}>
        <FormRow label="Country" note={place?.law === null ? undefined : "The EU and EEA countries and the UK are covered in this version."}>
          <Select
            label="Country"
            placeholder={choices ? "Pick a country" : "Loading…"}
            disabled={!choices || busy}
            search="Search countries"
            options={(choices ?? []).map((item) => ({ value: item.code, label: item.name, group: item.group }))}
            value={country}
            onChange={(next) => {
              setCountry(next);
              setState("");
            }}
          />
        </FormRow>
        {place && place.states.length > 0 && (
          <FormRow label="State" note={`Each state in ${place.name} has its own regulator for companies.`}>
            <Select
              label="State"
              placeholder="Pick your state"
              disabled={busy}
              options={place.states.map((item) => ({ value: item.code, label: item.name }))}
              value={state}
              onChange={setState}
            />
          </FormRow>
        )}
        {place?.law && (
          <>
            <FormRow label="Law">
              <span className={styles.lawName}>{place.law.name}</span>
              <span className={styles.muted}>{place.law.fullName}</span>
            </FormRow>
            <FormRow label="Deadline" note={place.law.extensionWords}>
              {place.law.ruleWords}
            </FormRow>
            <FormRow label="Regulator" note="Where a complaint goes when a company does not answer properly. Free to use.">
              {regulator ? regulator.name : "Pick your state to see it."}
            </FormRow>
          </>
        )}
      </div>

      {place && !place.law && (
        <Panel inner className={styles.notCovered} role="status">
          <div className={styles.notCoveredTitle}>
            <Icon name="failed" />
            <span>{place.name} is not covered in this version</span>
          </div>
          <p>
            This version covers only the EU, the EEA, and the UK. {place.name}'s law gives different rights and
            deadlines, and Downlink does not pretend they are the same.
          </p>
          <p>
            You can still keep a record of a request by hand. You write the letter yourself, and Downlink keeps the
            dates and notes, but works out no due date and offers no complaint.
          </p>
        </Panel>
      )}

      <div className={styles.actions}>
        {place && !place.law ? (
          <>
            <Button variant="primary" disabled={busy || saved} onClick={() => onSave(place.code, null)}>
              Keep records by hand
            </Button>
            <Button disabled={busy} onClick={() => setCountry("")}>
              Pick another country
            </Button>
          </>
        ) : (
          <>
            <Button
              variant="primary"
              disabled={busy || !pick.ready || saved}
              onClick={() => place && onSave(place.code, pick.state?.code ?? null)}
            >
              {place ? pick.useLabel : "Use this country"}
            </Button>
            <span className={styles.muted}>
              {saved ? "Saved. " : ""}You can change this later. A letter already sent keeps the law it was sent under.
            </span>
          </>
        )}
      </div>
      {place && !place.law && <p className={styles.faint}>Other countries' laws are planned, one at a time.</p>}
      <ErrorLine text={error} />
    </section>
  );
}
