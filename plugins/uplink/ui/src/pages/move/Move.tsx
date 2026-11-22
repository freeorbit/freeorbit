import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  openPart,
  pickFolder,
  pickSaveTarget,
  unwrap,
  useAction,
  useLive,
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
  const reload = useLive(() => unwrap(commands.uplinkMoveState()), pluginJobs(PLUGIN), {
    onData: (next) => {
      setView(next);
      if (!placed && next.state.ready) {
        const waiting = firstWaitingStep(next.state, next.state.provider?.siteName ?? "your provider");
        if (waiting) setStep(waiting.id as StepId);
        setPlaced(true);
      }
    },
    onError: (err) => setError(errorText(err)),
  });

  function retry() {
    setError(null);
    reload();
  }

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
  const provider = state?.provider;
  const site = provider?.siteName ?? "your provider";
  const address = state?.address;

  if (!state) {
    return (
      <div className={styles.page}>
        <MoveHeader checked={undefined} />
        {error ? (
          <LoadFailed title="Could not load the move" error={error} onRetry={retry} />
        ) : (
          <Placeholder state="loading">Loading the move…</Placeholder>
        )}
      </div>
    );
  }

  if (!state.ready || !provider || !address) {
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
      </div>
    );
  }

  const copy = state.copy ?? null;
  const item = { state, provider, site, busy, run };

  return (
    <div className={styles.page}>
      <MoveHeader
        checked={state.checkDone}
        lead={
          copy
            ? `Copy mail, contacts and calendar to ${address}, check the copy, then forward new mail. Gmail is not changed.`
            : `Bring mail, contacts and calendar into ${address} with ${site}'s own import, check the counts, then forward new mail. Gmail is not changed.`
        }
      />
      <PartLayout steps={moveSteps(state, site)} open={step} onOpen={setStep}>
          {step === "mail" && <MailStep {...item} address={address} savedTo={view.mailTo ?? null} onSave={() => void saveItem("mail")} />}
          {step === "contacts" && <ContactsStep {...item} savedTo={view.contactsTo ?? null} onSave={() => void saveItem("contacts")} />}
          {step === "calendar" && <CalendarStep {...item} savedTo={view.calendarTo ?? null} onSave={() => void saveItem("calendar")} />}
          {step === "check" && <CheckStep state={state} copy={copy} site={site} busy={busy} run={run} setError={setError} onBack={setStep} />}
          {step === "forward" && (
            <ForwardMail forward={state.forward} address={address} site={site} busy={busy} run={run} />
          )}
          {step === "filters" && (
            <FiltersAndLabels review={state.review} site={site} fromGmail={state.mailFromGmail} busy={busy} run={run} />
          )}
          <ErrorLine text={error} className={styles.error} />
      </PartLayout>
    </div>
  );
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
