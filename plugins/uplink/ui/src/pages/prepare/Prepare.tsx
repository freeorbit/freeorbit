import { useEffect, useRef, useState } from "react";

import { PLUGIN } from "../../plugin.ts";
import {
  commands,
  errorText,
  openAssistantPanel,
  pickFile,
  PROVIDERS_ACTION,
  type PrepareStatus,
  type ProviderChoice,
  type ProviderRow,
  type Setup as SetupState,
  unwrap,
  useAction,
  useAssistantActions,
  usePolled,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, PartHeader, PartLayout, Pill } from "@freeorbit/ui-kit";

import { StepHelp } from "../../StepHelp.tsx";
import { BringMail } from "./BringMail.tsx";
import { Bring } from "./BringTakeout.tsx";
import { prepareSteps, type StepId } from "./prepareSteps.ts";
import { Setup } from "./Setup.tsx";

import { archiveLine, sizeLines } from "../../format.ts";
import styles from "./Prepare.module.css";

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
  const [loaded, setLoaded] = useState(false);
  const [status, setStatus] = useState<PrepareStatus | null>(null);
  const [step, setStep] = useState<StepId>("connect");
  const [selected, setSelected] = useState<string | null>(null);
  const { busy, error, setError, run } = useAction();
  const opened = useRef(false);

  useEffect(() => {
    let gone = false;
    void (async () => {
      try {
        await unwrap(commands.uplinkStartJourney());
        const next = await unwrap(commands.uplinkProviderChoice());
        const nextSetup = await unwrap(commands.uplinkSetup());
        if (gone) return;
        setChoice(next);
        setSelected(next.pickedId ?? null);
        setSetup(nextSetup);
        setLoaded(true);
      } catch (err) {
        if (!gone) setError(errorText(err));
      }
    })();
    return () => {
      gone = true;
    };
  }, []);

  const reading = (last: PrepareStatus | null) => last?.phase === "running" || last?.extras === "running";
  usePolled(() => unwrap(commands.uplinkPrepareStatus()), (last) => (reading(last) ? 1000 : 5000), {
    onData: setStatus,
    onError: (err) => setError(errorText(err)),
  });

  // Open where the user left off. With a provider picked and no address yet,
  // that is setup, which is how a paused signup resumes (GM-06).
  useEffect(() => {
    if (opened.current || !loaded || !status) return;
    opened.current = true;
    if (setup && !setup.address) setStep("setup");
    else setStep(status.phase === "ready" ? "size" : "connect");
  }, [loaded, status, setup]);

  const [pickError, setPickError] = useState<string | null>(null);

  async function chooseArchive() {
    setError(null);
    const picked = await pickFile({
      title: "Choose a Takeout archive",
      filters: [{ name: "Takeout archive", extensions: ["zip", "tgz", "gz"] }],
    });
    if (!picked) return;
    // A refused pick is said beside the button that made it (E2E-035).
    setPickError(null);
    try {
      setStatus(await unwrap(commands.uplinkNoteArchive(picked)));
      setStep("connect");
    } catch (err) {
      setPickError(errorText(err));
    }
  }

  async function readArchive() {
    await run(async () => {
      setStatus(await unwrap(commands.uplinkReadArchive()));
      setStep("connect");
    });
  }

  async function forgetArchive() {
    await run(async () => {
      setStatus(await unwrap(commands.uplinkForgetArchive()));
      setStep("connect");
    });
  }

  async function resumeRead() {
    await run(async () => {
      await unwrap(commands.resumeJobs(PLUGIN));
      setStatus(await unwrap(commands.uplinkPrepareStatus()));
    });
  }

  const picked = choice?.providers.find((row) => row.id === choice.pickedId);
  const chosen = choice?.providers.find((row) => row.id === selected);
  const phase = status?.phase;
  // Prepare is done when the archive is read, a provider is picked, and the
  // new address is kept. Size of the job has nothing to do once it shows.
  const done = phase === "ready" && Boolean(setup?.address);

  return (
    <div className={styles.page}>
      <PartHeader
        plugin="Uplink"
        pluginHref={`#/plugins/${PLUGIN}`}
        title="Prepare"
        pill={<Pill tone={done ? "done" : "progress"}>{done ? "Done" : "In progress"}</Pill>}
        lead="Bring in your mail, see the size of the job, pick a provider, and set up the new account. Open any step."
      />
      <PartLayout
        steps={prepareSteps(status, picked?.name, setup, step)}
        open={step}
        onOpen={setStep}
        aside={
          status && <ArchiveAside status={status} busy={busy} onForget={() => void forgetArchive()} />
        }
      >
          {/* The first step always offers Gmail over IMAP beside the archive, tagged Advanced (GM-26, APP-19). */}
          {step === "connect" && status && (
            <BringMail
              status={status}
              busy={busy}
              onStatus={setStatus}
              onChoose={() => void chooseArchive()}
              onRead={() => void readArchive()}
              onForget={() => void forgetArchive()}
              run={run}
              takeout={
                <Bring
                  status={status}
                  busy={busy}
                  pickError={pickError}
                  onChoose={() => void chooseArchive()}
                  onRead={() => void readArchive()}
                  onForget={() => void forgetArchive()}
                  onResume={() => void resumeRead()}
                />
              }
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
          <ErrorLine text={error} className={styles.error} />
      </PartLayout>
    </div>
  );

  async function confirmPick() {
    if (!selected) return;
    await run(async () => {
      const next = await unwrap(commands.uplinkPickProvider(selected));
      setChoice(next);
      setSelected(next.pickedId ?? null);
      setSetup(await unwrap(commands.uplinkSetup()));
    });
  }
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
  const live = Boolean(status?.mailFromGmail);
  const lines = summary ? sizeLines(summary, live) : null;
  return (
    <div>
      <StepHelp stepId="prepare.size">
        {live
          ? "These counts were read from Gmail when it was connected. The service count is an estimate."
          : "These counts are a snapshot of the archive. The service count is an estimate."}
      </StepHelp>
      <h2 className={styles.detailTitle}>Size of the job</h2>
      {!summary && <p className={styles.intro}>This is shown after the archive is read.</p>}
      {lines && (
        <>
          <p className={styles.intro}>
            {live
              ? "Read live from Gmail when it was connected. Count again on the first step to refresh it."
              : "This is a snapshot. Mail that arrives after the export is not in it."}
          </p>
          {lines.counts.length > 0 && (
            <ul className={styles.sizeList}>
              {lines.counts.map((line) => (
                <li key={line}>{line}</li>
              ))}
            </ul>
          )}
          {lines.notes.map((line) => (
            <p key={line} className={styles.intro}>
              {line}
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
  const canAsk = useAssistantActions(PLUGIN).includes(PROVIDERS_ACTION);
  const { error: askError, run: runAsk } = useAction();
  // The panel's topic ends when the user leaves this step (GM-05).
  useEffect(() => {
    if (!canAsk) return;
    return () => void commands.clearAssistantTopic(PLUGIN);
  }, [canAsk]);

  const ask = () =>
    void runAsk(async () => {
      await unwrap(commands.askAssistantAbout(PLUGIN, PROVIDERS_ACTION, "", null));
      openAssistantPanel();
    });

  return (
    <div className={styles.choose}>
      <div className={styles.titleRow}>
        <h2 className={styles.detailTitle}>Choose a provider</h2>
        {canAsk && <Button onClick={ask}>Ask about these providers</Button>}
      </div>
      <StepHelp stepId="prepare.choose" title="About choosing a provider">
        Each row says what a provider offers. Nothing is scored or picked for you. You can change your pick later, and
        mail already copied stays.
      </StepHelp>
      <ErrorLine text={askError} />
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

/** The line beside the steps: which Gmail or which archive this works from. */
function ArchiveAside({ status, busy, onForget }: { status: PrepareStatus; busy: boolean; onForget: () => void }) {
  if (status.mailFromGmail) {
    return (
      <p className={styles.archiveLine}>
        Read-only. {status.gmail.connected ? "Connected to" : "Read from"} {status.gmail.server} as{" "}
        {status.gmail.user}. Gmail is unchanged.
      </p>
    );
  }
  if (!status.fileName) return null;
  return (
    <>
      <p className={styles.archiveLine}>{archiveLine(status)}</p>
      <button type="button" className={styles.forget} onClick={onForget} disabled={busy}>
        Forget this archive
      </button>
    </>
  );
}
