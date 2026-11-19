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
  type MoveItem,
  type MoveView,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, PartHeader, PartLayout, Pill } from "@freeorbit/ui-kit";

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
  useLive(() => unwrap(commands.uplinkMoveState()), pluginJobs(PLUGIN), {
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

  async function run(action: () => Promise<MoveView>) {
    await act(async () => setView(await action()));
  }

  async function saveItem(item: MoveItem) {
    setError(null);
    const path =
      item === "calendar"
        ? await pickFolder({ title: "Choose a folder for the calendar files" })
        : await pickSaveTarget({
            title: item === "mail" ? "Save the mail file" : "Save the contacts file",
            defaultPath: item === "mail" ? "gmail-mail.mbox" : "contacts.vcf",
            filters:
              item === "mail"
                ? [{ name: "Mail file", extensions: ["mbox"] }]
                : [{ name: "vCard", extensions: ["vcf"] }],
          });
    if (!path) return;
    await run(() => unwrap(commands.uplinkMoveSave(item, path)));
  }

  const state = view?.state;
  const provider = state?.provider;
  const site = provider?.siteName ?? "your provider";
  const address = state?.address;

  const header = (lead?: string) => (
    <PartHeader
      plugin="Uplink"
      pluginHref={`#/plugins/${PLUGIN}`}
      title="Move"
      pill={<Pill tone={state?.checkDone ? "done" : "progress"}>{state?.checkDone ? "Checked" : "In progress"}</Pill>}
      lead={lead}
      actions={state?.checkDone && <NextPart to="accounts" />}
    />
  );

  if (!state) {
    return (
      <div>
        {header(error ? undefined : "Loading…")}
        <ErrorLine text={error} className={styles.error} />
      </div>
    );
  }

  if (!state.ready || !provider || !address) {
    const need = !state.ready
      ? "Bring in your mail on Prepare first. The move works from it."
      : "Set up the new account on Prepare first, so the move knows where your mail goes.";
    return (
      <div>
        {header(need)}
        <Button variant="primary" onClick={() => openPart(PLUGIN, "prepare")}>
          Go to Prepare
        </Button>
      </div>
    );
  }

  const copy = state.copy ?? null;
  const item = { state, provider, site, busy, run };

  return (
    <div className={styles.page}>
      {header(
        copy
          ? `Copy mail, contacts and calendar to ${address}, check the copy, then forward new mail. Gmail is not changed.`
          : `Bring mail, contacts and calendar into ${address} with ${site}'s own import, check the counts, then forward new mail. Gmail is not changed.`,
      )}
      <PartLayout steps={moveSteps(state, site)} open={step} onOpen={setStep}>
          {step === "mail" && <MailStep {...item} address={address} savedTo={view.mailTo ?? null} onSave={() => void saveItem("mail")} />}
          {step === "contacts" && <ContactsStep {...item} savedTo={view.contactsTo ?? null} onSave={() => void saveItem("contacts")} />}
          {step === "calendar" && <CalendarStep {...item} savedTo={view.calendarTo ?? null} onSave={() => void saveItem("calendar")} />}
          {step === "check" && (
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
              onBack={(item) => setStep(item)}
            />
          )}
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
