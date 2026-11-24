import { useEffect, useState, type ComponentProps } from "react";

import {
  commands,
  openPart,
  pickFolder,
  pickSaveTarget,
  unwrap,
  useAction,
  useLiveLoad,
  pluginJobs,
  type CopyView,
  type MoveItem,
  type MoveView,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, LoadFailed, PartHeader, PartLayout, Pill, Placeholder } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { FiltersAndLabels, ForwardMail } from "./Followup.tsx";
import { MoveCheck } from "./MoveCheck.tsx";
import { CalendarStep, ContactsStep, MailStep } from "./MoveItems.tsx";
import { moveSteps, type StepId } from "./moveSteps.ts";
import { firstWaitingStep } from "./moveSteps.ts";
import styles from "./MoveSteps.module.css";
import { NextPart } from "../../parts/NextPart.tsx";

// gm-move-guided, gm-move-contacts, gm-move-calendar, gm-move-check (GM-07 to
// GM-10). The plugin saves files from the archive, and the user imports them
// with the provider's own import, or the IMAP copy does the mail.
export function Move() {
  const [view, setView] = useState<MoveView | null>(null);
  const [step, setStep] = useState<StepId>("mail");
  // The first load opens the step that waits on the user, so the overview's "Open <step>" lands there.
  const [placed, setPlaced] = useState(false);
  const { busy, error, setError, run: act } = useAction();

  useEffect(() => {
    void unwrap(commands.uplinkStartJourney()).catch(() => undefined);
  }, []);
  // A read's error stays apart from an action's, and leaves with the next good read (ERR-086).
  const { loadError, retry } = useLiveLoad(() => unwrap(commands.uplinkMoveState()), pluginJobs(PLUGIN), (next) => {
    setView(next);
    if (!placed && next.state.ready) {
      const waiting = firstWaitingStep(next.state, next.state.provider?.siteName ?? "your provider");
      if (waiting) setStep(waiting.id as StepId);
      setPlaced(true);
    }
  });

  async function run(action: () => Promise<MoveView>) {
    await act(async () => setView(await action()));
  }

  async function saveItem(item: MoveItem) {
    setError(null);
    const path = await pickTarget(item);
    if (!path) return;
    await run(() => unwrap(commands.uplinkMoveSave(item, path)));
  }

  const state = view?.state;
  if (!view || !state) return <MoveUnready state={null} loadError={loadError} onRetry={retry} />;
  const provider = state.provider;
  const address = state.address;
  if (!state.ready || !provider || !address) return <MoveUnready state={state} loadError={loadError} onRetry={retry} />;
  const site = provider.siteName ?? "your provider";

  return (
    <div className={styles.page}>
      <MoveHeader
        checked={state.checkDone}
        lead={
          state.copy
            ? `Copy mail, contacts and calendar to ${address}, check the copy, then forward new mail. Gmail is not changed.`
            : `Bring mail, contacts and calendar into ${address} with ${site}'s own import, check the counts, then forward new mail. Gmail is not changed.`
        }
      />
      <PartLayout steps={moveSteps(state, site)} open={step} onOpen={setStep}>
        <MoveStep
          step={step}
          view={view}
          item={{ state, provider, site, busy, run }}
          address={address}
          setError={setError}
          onSave={(saved) => void saveItem(saved)}
          onBack={setStep}
        />
        <ErrorLine text={error} className={styles.error} />
        <ErrorLine text={loadError} className={styles.error} />
      </PartLayout>
    </div>
  );
}

/** The page before the move can start: loading, the failed read, or the way back to Prepare. */
function MoveUnready({
  state,
  loadError,
  onRetry,
}: {
  state: MoveView["state"] | null;
  loadError: string | null;
  onRetry: () => void;
}) {
  if (!state) {
    return (
      <div className={styles.page}>
        <MoveHeader checked={undefined} />
        {loadError ? (
          <LoadFailed title="Could not load the move" error={loadError} onRetry={onRetry} />
        ) : (
          <Placeholder state="loading">Loading the move…</Placeholder>
        )}
      </div>
    );
  }
  return (
    <div className={styles.page}>
      <MoveHeader checked={state.checkDone} />
      <Placeholder
        state="empty"
        icon={state.ready ? "setup" : "takeout"}
        title={state.ready ? "Set up the new account on Prepare first" : "Bring in your mail on Prepare first"}
        action={
          <Button variant="primary" onClick={() => openPart(PLUGIN, "prepare")}>
            Go to Prepare
          </Button>
        }
      >
        {state.ready ? "The move needs to know where your mail goes." : "The move works from it."}
      </Placeholder>
      <ErrorLine text={loadError} className={styles.error} />
    </div>
  );
}

/** What every item step shares: the move, its provider, and the action runner. */
type ItemProps = Pick<ComponentProps<typeof MailStep>, "state" | "provider" | "site" | "busy" | "run">;

/** The open step's body (MOD-305). */
function MoveStep({
  step,
  view,
  item,
  address,
  setError,
  onSave,
  onBack,
}: {
  step: StepId;
  view: MoveView;
  item: ItemProps;
  address: string;
  setError: (error: string | null) => void;
  onSave: (item: MoveItem) => void;
  onBack: (step: StepId) => void;
}) {
  const { state, site, busy, run } = item;
  const copy = state.copy ?? null;
  switch (step) {
    case "mail":
      return <MailStep {...item} address={address} savedTo={view.mailTo ?? null} onSave={() => onSave("mail")} />;
    case "contacts":
      return <ContactsStep {...item} savedTo={view.contactsTo ?? null} onSave={() => onSave("contacts")} />;
    case "calendar":
      return <CalendarStep {...item} savedTo={view.calendarTo ?? null} onSave={() => onSave("calendar")} />;
    case "check":
      return <CheckStep state={state} copy={copy} site={site} busy={busy} run={run} setError={setError} onBack={onBack} />;
    case "forward":
      return <ForwardMail forward={state.forward} address={address} site={site} busy={busy} run={run} />;
    case "filters":
      return <FiltersAndLabels review={state.review} site={site} fromGmail={state.mailFromGmail} busy={busy} run={run} />;
    default:
      return null;
  }
}

/** The part's header: its pill says Checked once the copy is checked, with the way on to Accounts then. */
function MoveHeader({ checked, lead }: { checked: boolean | undefined; lead?: string }) {
  return (
    <PartHeader
      plugin="Uplink"
      pluginHref={`#/plugins/${PLUGIN}`}
      title="Move"
      pill={<Pill tone={checked ? "done" : "progress"}>{checked ? "Checked" : "In progress"}</Pill>}
      lead={lead}
      actions={checked && <NextPart to="accounts" />}
    />
  );
}

/** Where an item's file is saved: a folder for the calendar files, or a file for the mail or the contacts. */
function pickTarget(item: MoveItem): Promise<string | null> {
  return item === "calendar"
    ? pickFolder({ title: "Choose a folder for the calendar files" })
    : pickSaveTarget({
        title: item === "mail" ? "Save the mail file" : "Save the contacts file",
        defaultPath: item === "mail" ? "gmail-mail.mbox" : "contacts.vcf",
        filters:
          item === "mail"
            ? [{ name: "Mail file", extensions: ["mbox"] }]
            : [{ name: "vCard", extensions: ["vcf"] }],
      });
}

/** The check step: the counts to check, with the IMAP copy's count again, retry, and folder accept. */
function CheckStep({
  state,
  copy,
  site,
  busy,
  run,
  setError,
  onBack,
}: {
  state: MoveView["state"];
  copy: CopyView | null;
  site: string;
  busy: boolean;
  run: (action: () => Promise<MoveView>) => Promise<void>;
  setError: (error: string | null) => void;
  onBack: (step: StepId) => void;
}) {
  return (
    <MoveCheck
      rows={copy ? state.check.filter((row) => row.item !== "mail") : state.check}
      copy={copy}
      site={site}
      busy={busy}
      onCountAgain={() =>
        void run(async () => {
          const result = await unwrap(commands.uplinkCopyCount());
          if (result.problem) setError(result.problem);
          return result.view;
        })
      }
      onRetry={() => void run(() => unwrap(commands.uplinkCopyStart()))}
      onAcceptFolder={(name) => void run(() => unwrap(commands.uplinkCopyAccept(name)))}
      onCount={(item, count) => void run(() => unwrap(commands.uplinkMoveCount(item, count)))}
      onAccept={(item) => void run(() => unwrap(commands.uplinkMoveAccept(item)))}
      onBack={onBack}
    />
  );
}
