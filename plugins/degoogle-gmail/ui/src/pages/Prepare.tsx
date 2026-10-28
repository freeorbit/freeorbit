import { useEffect, useState } from "react";

import { commands, unwrap, type ProviderChoice, type ProviderRow } from "@dealphabet/plugin-client";
import { Button, Pill } from "@dealphabet/ui-kit";

import styles from "./Prepare.module.css";

const PLUGIN = "degoogle-gmail";

type StepId = "connect" | "size" | "choose" | "setup";

const FACTS: { key: keyof Pick<ProviderRow, "privacy" | "price" | "domain" | "encryption" | "storage">; label: string }[] =
  [
    { key: "privacy", label: "Privacy" },
    { key: "price", label: "Price" },
    { key: "domain", label: "Own domain" },
    { key: "encryption", label: "Encryption" },
    { key: "storage", label: "Storage" },
  ];

// gm-prepare. Connect and the size of the job are a later chunk, and setup is
// too. This page is the provider list and the pick (GM-03, GM-04).
export function Prepare() {
  const [choice, setChoice] = useState<ProviderChoice | null>(null);
  const [step, setStep] = useState<StepId>("choose");
  const [selected, setSelected] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let gone = false;
    void (async () => {
      try {
        await unwrap(commands.gmailStartJourney());
        const next = await unwrap(commands.gmailProviderChoice());
        if (gone) return;
        setChoice(next);
        setSelected(next.pickedId ?? null);
      } catch (err) {
        if (!gone) setError(err instanceof Error ? err.message : String(err));
      }
    })();
    return () => {
      gone = true;
    };
  }, []);

  async function confirmPick() {
    if (!selected) return;
    setBusy(true);
    setError(null);
    try {
      const next = await unwrap(commands.gmailPickProvider(selected));
      setChoice(next);
      setSelected(next.pickedId ?? null);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  const picked = choice?.providers.find((row) => row.id === choice.pickedId);
  const chosen = choice?.providers.find((row) => row.id === selected);

  const steps: { id: StepId; title: string; note: string }[] = [
    { id: "connect", title: "Connect Gmail", note: "Not yet" },
    { id: "size", title: "Size of the job", note: "Not yet" },
    {
      id: "choose",
      title: "Choose a provider",
      note: picked ? picked.name : "In progress",
    },
    {
      id: "setup",
      title: "Set up the new account",
      note: picked ? "Setup comes later" : "Needs a provider picked.",
    },
  ];

  return (
    <div>
      <div className={styles.crumb}>
        <a href={`#/plugins/${PLUGIN}`}>De-Google Gmail</a>
        <span> / </span>
        <span>Prepare</span>
      </div>
      <div className={styles.titleRow}>
        <h1 className={styles.title}>Prepare</h1>
        <Pill>In progress</Pill>
      </div>
      <p className={styles.lead}>
        Connect Gmail, see the size of the job, pick a provider, and set up the new account. Open any step.
      </p>
      <div className={styles.layout}>
        <div className={styles.steps}>
          {steps.map((item) => (
            <button
              key={item.id}
              type="button"
              className={step === item.id ? `${styles.step} ${styles.stepOpen}` : styles.step}
              onClick={() => setStep(item.id)}
            >
              <span className={styles.stepTitle}>{item.title}</span>
              <span className={styles.stepNote}>{item.note}</span>
            </button>
          ))}
        </div>
        <section className={styles.detail}>
          {step === "connect" && (
            <>
              <h2 className={styles.detailTitle}>Connect Gmail</h2>
              <p>Connecting Gmail comes in a later step. Nothing is read yet.</p>
            </>
          )}
          {step === "size" && (
            <>
              <h2 className={styles.detailTitle}>Size of the job</h2>
              <p>This is shown after Gmail is connected, which comes in a later step.</p>
            </>
          )}
          {step === "setup" && (
            <>
              <h2 className={styles.detailTitle}>Set up the new account</h2>
              <p>
                {picked
                  ? `You picked ${picked.name}. The setup guide for it comes in a later step.`
                  : "Pick a provider first. The setup guide matches the one you pick."}
              </p>
            </>
          )}
          {step === "choose" && choice && (
            <Providers
              choice={choice}
              selected={selected}
              chosenName={chosen?.name ?? null}
              busy={busy}
              onSelect={setSelected}
              onUse={() => void confirmPick()}
            />
          )}
          {step === "choose" && !choice && !error && <p>Loading the providers…</p>}
          {error && (
            <p role="alert" className={styles.error}>
              {error}
            </p>
          )}
        </section>
      </div>
    </div>
  );
}

function Providers({
  choice,
  selected,
  chosenName,
  busy,
  onSelect,
  onUse,
}: {
  choice: ProviderChoice;
  selected: string | null;
  chosenName: string | null;
  busy: boolean;
  onSelect: (id: string) => void;
  onUse: () => void;
}) {
  return (
    <div className={styles.choose}>
      <h2 className={styles.detailTitle}>Choose a provider</h2>
      <p className={styles.intro}>What each provider offers. Nothing is picked for you.</p>
      <div className={styles.list} role="radiogroup" aria-label="Providers">
        {choice.providers.map((row) => (
          <label key={row.id} className={selected === row.id ? `${styles.row} ${styles.selected}` : styles.row}>
            <span className={styles.rowName}>
              <input
                type="radio"
                name="provider"
                checked={selected === row.id}
                onChange={() => onSelect(row.id)}
              />
              <span className={styles.name}>{row.name}</span>
              <span className={styles.chosenFor}>{row.chosenFor}</span>
            </span>
            <dl className={styles.facts}>
              {FACTS.map((fact) => (
                <div key={fact.key}>
                  <dt>{fact.label}</dt>
                  <dd>{row[fact.key]}</dd>
                </div>
              ))}
            </dl>
          </label>
        ))}
      </div>
      <p className={styles.snapshot}>
        From our provider snapshot, {choice.snapshot}. {choice.note}
      </p>
      <div className={styles.useRow}>
        <Button variant="primary" disabled={!chosenName || busy} onClick={onUse}>
          {chosenName ? `Use ${chosenName}` : "Pick a provider"}
        </Button>
        {chosenName && <span>You can change this later. Mail already copied stays.</span>}
      </div>
    </div>
  );
}
