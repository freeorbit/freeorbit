import { useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";

import {
  commands,
  unwrap,
  type PrepareStatus,
  type ProviderChoice,
  type ProviderRow,
  type Setup as SetupState,
} from "@dealphabet/plugin-client";
import { Button, Pill } from "@dealphabet/ui-kit";

import { StepHelp } from "../StepHelp.tsx";
import { Setup } from "./Setup.tsx";

import {
  archiveLine,
  bringNote,
  counted,
  fileSizeLabel,
  formatBytes,
  missingLine,
  percent,
  sizeNote,
} from "../format.ts";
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

// gm-prepare. Bring in a Takeout archive, then the size of that snapshot,
// then the provider list (GM-01, GM-02, GM-03, GM-04), then the new account
// (GM-06, GM-24). The page works with the assistant off.
export function Prepare() {
  const [choice, setChoice] = useState<ProviderChoice | null>(null);
  const [setup, setSetup] = useState<SetupState | null>(null);
  const [advanced, setAdvanced] = useState(false);
  const [loaded, setLoaded] = useState(false);
  const [status, setStatus] = useState<PrepareStatus | null>(null);
  const [step, setStep] = useState<StepId>("connect");
  const [selected, setSelected] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const opened = useRef(false);

  useEffect(() => {
    let gone = false;
    void (async () => {
      try {
        await unwrap(commands.gmailStartJourney());
        const next = await unwrap(commands.gmailProviderChoice());
        const nextSetup = await unwrap(commands.gmailSetup());
        const state = await unwrap(commands.appState());
        if (gone) return;
        setChoice(next);
        setSelected(next.pickedId ?? null);
        setSetup(nextSetup);
        setAdvanced(state.advancedMode);
        setLoaded(true);
      } catch (err) {
        if (!gone) setError(err instanceof Error ? err.message : String(err));
      }
    })();
    return () => {
      gone = true;
    };
  }, []);

  useEffect(() => {
    let gone = false;
    let timer = 0;
    async function tick() {
      try {
        const next = await unwrap(commands.gmailPrepareStatus());
        if (gone) return;
        setStatus(next);
      } catch (err) {
        if (!gone) setError(err instanceof Error ? err.message : String(err));
      }
      if (!gone) timer = window.setTimeout(() => void tick(), 1000);
    }
    void tick();
    return () => {
      gone = true;
      window.clearTimeout(timer);
    };
  }, []);

  // Open where the user left off. With a provider picked and no address yet,
  // that is setup, which is how a paused signup resumes (GM-06).
  useEffect(() => {
    if (opened.current || !loaded || !status) return;
    opened.current = true;
    if (setup && !setup.address) setStep("setup");
    else setStep(status.phase === "ready" ? "size" : "connect");
  }, [loaded, status, setup]);

  async function chooseArchive() {
    setError(null);
    const picked = await open({
      multiple: false,
      directory: false,
      title: "Choose a Takeout archive",
      filters: [{ name: "Takeout archive", extensions: ["zip", "tgz", "gz"] }],
    });
    if (typeof picked !== "string") return;
    setBusy(true);
    try {
      setStatus(await unwrap(commands.gmailNoteArchive(picked)));
      setStep("connect");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function readArchive() {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailReadArchive()));
      setStep("connect");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function forgetArchive() {
    setBusy(true);
    setError(null);
    try {
      setStatus(await unwrap(commands.gmailForgetArchive()));
      setStep("connect");
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function resumeRead() {
    setBusy(true);
    setError(null);
    try {
      await unwrap(commands.resumeJobs(PLUGIN));
      setStatus(await unwrap(commands.gmailPrepareStatus()));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  const picked = choice?.providers.find((row) => row.id === choice.pickedId);
  const chosen = choice?.providers.find((row) => row.id === selected);
  const phase = status?.phase;
  // Prepare is done when the archive is read, a provider is picked, and the
  // new address is kept. Size of the job has nothing to do once it shows.
  const done = phase === "ready" && Boolean(setup?.address);

  // Done and waiting-on-you notes use the accent, as on gm-prepare-setup.
  const steps: { id: StepId; title: string; note: string; accent?: boolean }[] = [
    { id: "connect", title: "Bring in your Takeout", note: bringNote(phase), accent: phase === "ready" },
    { id: "size", title: "Size of the job", note: sizeNote(status?.summary, phase) },
    {
      id: "choose",
      title: "Choose a provider",
      note: picked ? picked.name : step === "choose" ? "In progress" : "Not started",
      accent: Boolean(picked),
    },
    {
      id: "setup",
      title: "Set up the new account",
      note: setup?.address ? setup.address.address : picked ? "Waiting on you" : "Needs a provider picked.",
      accent: Boolean(setup),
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
        <Pill tone={done ? "accent" : "neutral"}>{done ? "Done" : "In progress"}</Pill>
      </div>
      <p className={styles.lead}>
        Bring in a Takeout archive, see the size of the job, pick a provider, and set up the new account. Open any
        step.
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
              <span className={item.accent ? `${styles.stepNote} ${styles.stepNoteAccent}` : styles.stepNote}>
                {item.note}
              </span>
            </button>
          ))}
          {status?.fileName && (
            <div className={styles.archive}>
              <p>{archiveLine(status)}</p>
              <button type="button" className={styles.forget} onClick={() => void forgetArchive()} disabled={busy}>
                Forget this archive
              </button>
            </div>
          )}
        </div>
        <section className={styles.detail}>
          {step === "connect" && (
            <Bring
              status={status}
              busy={busy}
              onChoose={() => void chooseArchive()}
              onRead={() => void readArchive()}
              onForget={() => void forgetArchive()}
              onResume={() => void resumeRead()}
            />
          )}
          {step === "size" && (
            <Size
              status={status}
              busy={busy}
              onContinue={() => setStep("choose")}
              onStop={() => void forgetArchive()}
            />
          )}
          {step === "setup" && loaded && (
            <Setup
              setup={setup}
              advanced={advanced}
              onChange={setSetup}
              onChooseProvider={() => setStep("choose")}
            />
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

  async function confirmPick() {
    if (!selected) return;
    setBusy(true);
    setError(null);
    try {
      const next = await unwrap(commands.gmailPickProvider(selected));
      setChoice(next);
      setSelected(next.pickedId ?? null);
      setSetup(await unwrap(commands.gmailSetup()));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }
}

function Bring({
  status,
  busy,
  onChoose,
  onRead,
  onForget,
  onResume,
}: {
  status: PrepareStatus | null;
  busy: boolean;
  onChoose: () => void;
  onRead: () => void;
  onForget: () => void;
  onResume: () => void;
}) {
  const phase = status?.phase ?? "none";
  return (
    <div>
      <StepHelp stepId="prepare.connect">
        The archive is read-only. It reads message headers, contacts, and calendars. The file and Gmail are not
        changed.
      </StepHelp>
      <h2 className={styles.detailTitle}>Bring in your Takeout</h2>
      <p className={styles.intro}>
        This reads a Google Takeout archive you already downloaded. It is read-only. The file stays where it is, and
        Gmail is not changed.
      </p>
      <p className={styles.intro}>
        It reads message headers, enough to measure the mailbox and to find services later, plus contacts and calendars.
      </p>
      {phase === "none" && (
        <Button variant="primary" onClick={onChoose} disabled={busy}>
          Choose a Takeout archive
        </Button>
      )}
      {phase === "noted" && status && (
        <>
          <p>
            {status.fileName}, {fileSizeLabel(status.fileBytes, status.fileParts)}. The archive has not been read yet.
          </p>
          <div className={styles.useRow}>
            <Button variant="primary" onClick={onRead} disabled={busy}>
              Read this archive
            </Button>
            <Button onClick={onForget} disabled={busy}>
              Forget this archive
            </Button>
          </div>
        </>
      )}
      {phase === "running" && status && (
        <p role="status">
          {status.total > 0
            ? `Reading the archive… ${percent(status.done, status.total)}`
            : "Reading the archive…"}
        </p>
      )}
      {phase === "paused" && (
        <>
          <p>Reading paused. Resume continues from the messages already counted.</p>
          <Button variant="primary" onClick={onResume} disabled={busy}>
            Resume
          </Button>
        </>
      )}
      {phase === "failed" && status && (
        <>
          <p role="alert" className={styles.error}>
            {status.message}
          </p>
          <div className={styles.useRow}>
            <Button variant="primary" onClick={onRead} disabled={busy}>
              Try again
            </Button>
            <Button onClick={onForget} disabled={busy}>
              Forget this archive
            </Button>
          </div>
        </>
      )}
      {phase === "ready" && status && (
        <>
          <p>{archiveLine(status)}</p>
          <div className={styles.useRow}>
            <Button onClick={onChoose} disabled={busy}>
              Choose a different archive
            </Button>
            <Button onClick={onForget} disabled={busy}>
              Forget this archive
            </Button>
          </div>
        </>
      )}
    </div>
  );
}

function Size({
  status,
  busy,
  onContinue,
  onStop,
}: {
  status: PrepareStatus | null;
  busy: boolean;
  onContinue: () => void;
  onStop: () => void;
}) {
  const summary = status?.summary;
  return (
    <div>
      <StepHelp stepId="prepare.size">
        These counts are a snapshot of the archive. The service count is an estimate.
      </StepHelp>
      <h2 className={styles.detailTitle}>Size of the job</h2>
      {!summary && <p className={styles.intro}>This is shown after the archive is read.</p>}
      {summary && (
        <>
          <p className={styles.intro}>This is a snapshot. Mail that arrives after the export is not in it.</p>
          <ul className={styles.sizeList}>
            <li>{counted(summary.messages, "message", "messages")}</li>
            <li>Mailbox {formatBytes(summary.mailboxBytes)}</li>
            <li>{counted(summary.contacts, "contact", "contacts")}</li>
            <li>{counted(summary.calendars, "calendar", "calendars")}</li>
            <li>About {counted(summary.serviceEstimate, "service", "services")}, an estimate</li>
          </ul>
          {summary.missing.map((key) => (
            <p key={key} className={styles.intro}>
              {missingLine(key)}
            </p>
          ))}
          <div className={styles.useRow}>
            <Button variant="primary" onClick={onContinue}>
              Continue
            </Button>
            <Button onClick={onStop} disabled={busy}>
              Stop
            </Button>
          </div>
          <p className={styles.snapshot}>Stop forgets this archive and the summary. The file stays where it is.</p>
        </>
      )}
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
      <StepHelp stepId="prepare.choose" title="About choosing a provider">
        Each row says what a provider offers. Nothing is scored or picked for you. You can change your pick later, and
        mail already copied stays.
      </StepHelp>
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
