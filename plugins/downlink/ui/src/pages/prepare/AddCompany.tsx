import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  type MyCompany,
  type OwnCompany,
  type OwnProblems,
  unwrap,
  useAction,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, RefusedLine, TextArea, TextField } from "@freeorbit/ui-kit";

import { StepHelp } from "../../parts/StepHelp.tsx";
import { today } from "../../text/today.ts";
import styles from "./Companies.module.css";

const EMPTY: OwnCompany = { name: "", email: "", form: "", postal: "" };

function fromCompany(company: MyCompany | null): OwnCompany {
  if (!company) return EMPTY;
  const { email, form, postal } = company.contact;
  return { name: company.name, email: email ?? "", form: form ?? "", postal: postal ?? "" };
}

/** As long as the list search waits for a pause (PERF-072). */
const CHECK_PAUSE_MS = 150;

// dr-prepare-add: a company the list does not have, or editing one the user
// added (DR-04). Each field says what is wrong under it, and Save waits.
export function AddCompany({
  company,
  onDone,
}: {
  company: MyCompany | null;
  /** `listed` names the list entry a new name matched, which it now uses (DR-04). */
  onDone: (saved: MyCompany | null, existing: boolean, listed?: string | null) => void;
}) {
  const [input, setInput] = useState<OwnCompany>(() => fromCompany(company));
  const [problems, setProblems] = useState<OwnProblems | null>(null);
  const { busy, error, setError, run } = useAction();

  // Checked once typing pauses, not on each key (PERF-072). Save checks again
  // in the backend, so a quick Save never stores what the check would refuse.
  useEffect(() => {
    let gone = false;
    const wait = setTimeout(() => {
      unwrap(commands.downlinkCheckOwn(input))
        .then((next) => {
          if (!gone) setProblems(next);
        })
        .catch((err) => {
          if (!gone) setError(errorText(err));
        });
    }, CHECK_PAUSE_MS);
    return () => {
      gone = true;
      clearTimeout(wait);
    };
  }, [input]);

  const ready = problems !== null && !problems.name && !problems.email && !problems.form && !problems.contact;
  const name = input.name.trim();

  async function save() {
    await run(async () => {
      const saved = await unwrap(commands.downlinkSaveOwn(company?.id ?? null, input, today()));
      if (saved.kind === "problems") setProblems(saved.problems);
      else onDone(saved.company, saved.kind === "existing", saved.kind === "saved" ? saved.listed : null);
    });
  }

  function field(key: keyof OwnCompany, label: string, placeholder: string, problem: string | null | undefined) {
    const id = `own-${key}`;
    return (
      <div className={styles.formRow}>
        <label htmlFor={id} className={styles.formLabel}>
          {label}:
        </label>
        <div className={styles.formField}>
          {key === "postal" ? (
            <TextArea
              id={id}
              className={styles.input}
              rows={3}
              value={input[key]}
              placeholder={placeholder}
              onChange={(event) => setInput({ ...input, [key]: event.target.value })}
            />
          ) : (
            <TextField
              id={id}
              className={styles.input}
              invalid={Boolean(problem)}
              value={input[key]}
              placeholder={placeholder}
              aria-invalid={Boolean(problem)}
              onChange={(event) => setInput({ ...input, [key]: event.target.value })}
            />
          )}
          {problem && <RefusedLine announce={false}>{problem}</RefusedLine>}
        </div>
      </div>
    );
  }

  // The name's problem waits until something is typed, so an empty form opens quietly.
  const touched = Object.values(input).some((value) => value.trim());
  return (
    <section>
      <h2 className={styles.title}>{company ? `Edit ${company.name}` : "Add a company"}</h2>
      <StepHelp stepId="add-company" title="About adding a company">
        A privacy contact is usually in the company's privacy policy, near "data protection" or "your rights". Give at
        least one way to reach them.
      </StepHelp>
      <div className={styles.form}>
        {field("name", "Name", "The company's name", touched ? problems?.name : null)}
        {field("email", "Privacy email", "privacy@company.example", problems?.email)}
        {field("form", "Web form", "https://", problems?.form)}
        {field("postal", "Postal address", "For a letter by post", null)}
        <p className={touched && problems?.contact ? styles.contactNeeded : styles.muted}>At least one of the three.</p>
      </div>
      <div className={styles.actions}>
        <Button variant="primary" disabled={busy || !ready} onClick={() => void save()}>
          {/* A long name would run off the button, so it says "the company" instead (E2E-016). */}
          {company ? "Save" : name && [...name].length <= 40 ? `Add ${name}` : "Add the company"}
        </Button>
        <Button disabled={busy} onClick={() => onDone(null, false)}>
          Cancel
        </Button>
        <span className={styles.muted}>Saved on this computer. The row will say you added it.</span>
      </div>
      <ErrorLine text={error} />
    </section>
  );
}
