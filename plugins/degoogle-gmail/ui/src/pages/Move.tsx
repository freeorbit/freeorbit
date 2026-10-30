import { useEffect, useState } from "react";

import {
  commands,
  errorText,
  pickFolder,
  pickSaveTarget,
  unwrap,
  usePolled,
  type CopyView,
  type ItemStatus,
  type MoveItem,
  type MoveView,
} from "@dealphabet/plugin-client";
import { Button, PartHeader, PartLayout, Pill, type IconName, type StatusState } from "@dealphabet/ui-kit";

import { counted, percent } from "../format.ts";
import { CopyMail } from "./Copy.tsx";
import { FiltersAndLabels, ForwardMail, forwardNote, reviewNote } from "./Followup.tsx";
import { MoveCheck } from "./MoveCheck.tsx";
import { Choices, MoveItemStep, NAMES, NeedsArchive } from "./MoveItemStep.tsx";
import styles from "./MoveSteps.module.css";

const PLUGIN = "degoogle-gmail";

type StepId = MoveItem | "check" | "forward" | "filters";

// gm-move-guided, gm-move-contacts, gm-move-calendar, gm-move-check (GM-07 to
// GM-10). The plugin saves files from the archive, and the user imports them
// with the provider's own import. The IMAP copy is chunk 14b.
export function Move() {
  const [view, setView] = useState<MoveView | null>(null);
  const [step, setStep] = useState<StepId>("mail");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    void unwrap(commands.gmailStartJourney()).catch(() => undefined);
  }, []);
  usePolled(() => unwrap(commands.gmailMoveState()), 1000, {
    onData: setView,
    onError: (err) => setError(errorText(err)),
  });

  async function run(action: () => Promise<MoveView>) {
    setBusy(true);
    setError(null);
    try {
      setView(await action());
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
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
    await run(() => unwrap(commands.gmailMoveSave(item, path)));
  }

  const state = view?.state;
  const provider = state?.provider;
  const site = provider?.siteName ?? "your provider";
  const address = state?.address;

  const header = (lead?: string) => (
    <PartHeader
      plugin="De-Google Gmail"
      pluginHref={`#/plugins/${PLUGIN}`}
      title="Move"
      pill={<Pill tone={state?.checkDone ? "done" : "progress"}>{state?.checkDone ? "Checked" : "In progress"}</Pill>}
      lead={lead}
    />
  );

  if (!state) {
    return (
      <div>
        {header(error ? undefined : "Loading…")}
        {error && <p role="alert" className={styles.error}>{error}</p>}
      </div>
    );
  }

  if (!state.ready || !provider || !address) {
    const need = !state.ready
      ? "Bring in your Takeout on Prepare first. The files are saved from it."
      : "Set up the new account on Prepare first, so the move knows where your mail goes.";
    return (
      <div>
        {header(need)}
        <Button variant="primary" onClick={() => (window.location.hash = `#/plugins/${PLUGIN}/prepare`)}>
          Go to Prepare
        </Button>
      </div>
    );
  }

  const includedCalendars = state.calendars.filter((c) => c.included).length;
  const copy = state.copy ?? null;
  const copyDiff = copy?.folders.find(
    (f) => f.included && f.state === "copied" && f.counted != null && f.counted !== f.count && !f.accepted,
  );
  const firstDiff = state.check.find(
    (row) => row.result === "differs" && !row.accepted && !(copy && row.item === "mail"),
  );

  // With mail from Gmail over IMAP and no archive, a saved-file item has
  // nothing to save from (GM-26). Skipped stays skipped.
  const needsArchive = (item: ItemStatus) => state.mailFromGmail && !state.archive && item.state !== "skipped";
  const fromArchive = (item: ItemStatus, size: string) =>
    needsArchive(item) ? { note: "Needs a Takeout archive.", state: "none" as const } : itemNote(item, site, size);

  const steps: { id: StepId; title: string; note: string; state?: StatusState; icon: IconName }[] = [
    {
      id: "mail",
      title: "Mail",
      icon: "mail",
      ...(copy
        ? fromGmail(copyNote(copy), state.mailFromGmail)
        : fromArchive(state.mail, `${state.messagesInFile.toLocaleString()} messages`)),
    },
    {
      id: "contacts",
      title: "Contacts",
      icon: "contacts",
      ...fromArchive(state.contactsItem, counted(state.contacts, "contact", "contacts")),
    },
    {
      id: "calendar",
      title: "Calendar",
      icon: "calendar",
      ...fromArchive(state.calendar, counted(state.calendars.length, "calendar", "calendars")),
    },
    {
      id: "check",
      title: "Check the copy",
      icon: "checkCopy",
      ...(state.checkDone
        ? { note: "Done", state: "done" as const }
        : copyDiff
          ? { note: `${copyDiff.name} differs. Waiting on you.`, state: "waiting" as const }
          : firstDiff
          ? { note: `${NAMES[firstDiff.item]} differs. Waiting on you.`, state: "waiting" as const }
          : state.check.some((row) => row.result === "waiting" && !(copy && row.item === "mail"))
            ? { note: "Waiting on you", state: "waiting" as const }
            : { note: "Ready after an import.", state: "none" as const }),
    },
    { id: "forward", title: "Forward new mail", icon: "forward", ...forwardNote(state.forward) },
    { id: "filters", title: "Filters and labels", icon: "filters", ...reviewNote(state.review) },
  ];

  return (
    <div>
      {header(
        copy
          ? `Copy mail, contacts and calendar to ${address}, check the copy, then forward new mail. Gmail is not changed.`
          : `Bring mail, contacts and calendar into ${address} with ${site}'s own import, check the counts, then forward new mail. Gmail is not changed.`,
      )}
      <PartLayout steps={steps} open={step} onOpen={setStep}>
          {step === "mail" && copy && (
            <CopyMail copy={copy} provider={provider} address={address} busy={busy} run={run} />
          )}
          {step === "mail" && !copy && needsArchive(state.mail) && (
            <NeedsArchive item="mail" site={site} busy={busy} onSkip={() => undefined} />
          )}
          {step === "mail" && !copy && !needsArchive(state.mail) && (
            <MoveItemStep
              item="mail"
              status={state.mail}
              savedTo={view.mailTo ?? null}
              site={site}
              busy={busy}
              help={`This app cannot write to a ${site} mailbox. It saves your mail as one file, and ${site}'s own import reads it. Nothing in Gmail changes. Untick a folder to leave it out.`}
              helpTitle={`About bringing mail to ${site}`}
              note={
                provider.mailCopy === "imap"
                  ? `This app will copy mail to ${site} itself in a later version. Until then, save the file and use ${site}'s import if it has one.`
                  : null
              }
              choices={
                <Choices
                  label="Folders in the archive"
                  head={["Folder", "Messages", "In the file"]}
                  rows={state.folders}
                  unit=""
                  busy={busy}
                  onToggle={(row) => void run(() => unwrap(commands.gmailMoveChoose("folder", row.name, !row.included)))}
                  footnote="A message with more than one folder stays in the file if any of them is ticked."
                />
              }
              saveLine={`Save your mail as one file. ${state.messagesInFile.toLocaleString()} messages.`}
              saveLabel="Save the mail file"
              canSave={state.messagesInFile > 0}
              openLine={`Open ${site}'s import, and choose to import from a file. Pick the file you saved.`}
              openLabel={`Open ${site}'s import page`}
              openUrl={provider.mailImport}
              doneLine={`Come back when ${site} says the import finished.`}
              doneLabel="I imported it"
              onSave={() => void saveItem("mail")}
              onMark={(next) => void run(() => unwrap(commands.gmailMoveMark("mail", next)))}
              onResume={() => void run(async () => (await unwrap(commands.resumeJobs(PLUGIN)), unwrap(commands.gmailMoveState())))}
            />
          )}
          {step === "contacts" && needsArchive(state.contactsItem) && (
            <NeedsArchive
              item="contacts"
              site={site}
              busy={busy}
              onSkip={() => void run(() => unwrap(commands.gmailMoveMark("contacts", "skipped")))}
            />
          )}
          {step === "contacts" && !needsArchive(state.contactsItem) && (
            <MoveItemStep
              item="contacts"
              status={state.contactsItem}
              savedTo={view.contactsTo ?? null}
              site={site}
              busy={busy}
              helpTitle={`About bringing contacts to ${site}`}
              help={`Your contacts are saved as one vCard file, and you import it in ${site}'s contacts. Skip this if you do not want them moved. You can still go on.`}
              lead={`${counted(state.contacts, "contact", "contacts")} in the archive.`}
              canSkip
              saveLine="Save your contacts as one file."
              saveLabel="Save the contacts file"
              canSave={state.contacts > 0}
              openLine={`Open ${site}'s contacts, and import the file you saved.`}
              openLabel={`Open ${site}'s contacts`}
              openUrl={provider.contactsImport}
              doneLine={`Come back when the contacts show in ${site}.`}
              doneLabel="I imported them"
              footnote={`If an import fails, save the file again and import it again. Contacts already in ${site} stay.`}
              onSave={() => void saveItem("contacts")}
              onMark={(next) => void run(() => unwrap(commands.gmailMoveMark("contacts", next)))}
            />
          )}
          {step === "calendar" && needsArchive(state.calendar) && (
            <NeedsArchive
              item="calendar"
              site={site}
              busy={busy}
              onSkip={() => void run(() => unwrap(commands.gmailMoveMark("calendar", "skipped")))}
            />
          )}
          {step === "calendar" && !needsArchive(state.calendar) && (
            <MoveItemStep
              item="calendar"
              status={state.calendar}
              savedTo={view.calendarTo ?? null}
              site={site}
              busy={busy}
              helpTitle={`About bringing calendars to ${site}`}
              help={`Each calendar is saved as its own iCal file, and you import them in ${site}'s calendar. Gmail's calendars are not changed. Untick a calendar to leave it out, or skip calendars.`}
              canSkip
              choices={
                <Choices
                  label="Calendars in the archive"
                  head={["Calendar", "Events", "In the files"]}
                  rows={state.calendars}
                  unit=" events"
                  busy={busy}
                  onToggle={(row) =>
                    void run(() => unwrap(commands.gmailMoveChoose("calendar", row.name, !row.included)))
                  }
                />
              }
              saveLine={`Save ${counted(includedCalendars, "calendar", "calendars")} as iCal files.`}
              saveLabel="Save the calendar files"
              canSave={includedCalendars > 0}
              openLine={`Open ${site}'s calendar, and import each file into a calendar there.`}
              openLabel={`Open ${site}'s calendar`}
              openUrl={provider.calendarImport}
              doneLine={`Come back when the events show in ${site}.`}
              doneLabel="I imported them"
              onSave={() => void saveItem("calendar")}
              onMark={(next) => void run(() => unwrap(commands.gmailMoveMark("calendar", next)))}
            />
          )}
          {step === "check" && (
            <MoveCheck
              rows={copy ? state.check.filter((row) => row.item !== "mail") : state.check}
              copy={copy}
              site={site}
              busy={busy}
              onCountAgain={() =>
                void run(async () => {
                  const result = await unwrap(commands.gmailCopyCount());
                  if (result.problem) setError(result.problem);
                  return result.view;
                })
              }
              onRetry={() => void run(() => unwrap(commands.gmailCopyStart()))}
              onAcceptFolder={(name) => void run(() => unwrap(commands.gmailCopyAccept(name)))}
              onCount={(item, count) => void run(() => unwrap(commands.gmailMoveCount(item, count)))}
              onAccept={(item) => void run(() => unwrap(commands.gmailMoveAccept(item)))}
              onBack={(item) => setStep(item)}
            />
          )}
          {step === "forward" && (
            <ForwardMail forward={state.forward} address={address} site={site} busy={busy} run={run} />
          )}
          {step === "filters" && <FiltersAndLabels review={state.review} site={site} busy={busy} run={run} />}
          {error && (
            <p role="alert" className={styles.error}>
              {error}
            </p>
          )}
      </PartLayout>
    </div>
  );
}

/** The Mail step's note says when the mail comes from Gmail over IMAP (GM-26). */
function fromGmail(note: { note: string; state?: StatusState }, gmail: boolean): { note: string; state?: StatusState } {
  if (!gmail || !note.note.startsWith("Ready.")) return note;
  return { ...note, note: `${note.note.replace(/\.$/, "")}, from Gmail over IMAP.` };
}

/** The Mail step's note when this app copies over IMAP. */
function copyNote(copy: CopyView): { note: string; state?: StatusState } {
  const ticked = copy.folders.filter((f) => f.included);
  const copied = ticked.reduce((sum, f) => sum + f.copied, 0);
  const failed = ticked.filter((f) => f.state === "failed").length;
  if (copy.running) {
    const pct = copy.copies ? Math.round((copied / copy.copies) * 100) : 0;
    return { note: `Copying, ${pct}%.${failed ? ` ${failed} failed.` : ""}`, state: "progress" };
  }
  if (copy.paused) return { note: "Copying paused", state: "waiting" };
  if (failed) return { note: `${failed} ${failed === 1 ? "folder" : "folders"} failed. Retry it.`, state: "failed" };
  if (ticked.length > 0 && ticked.every((f) => f.state === "copied")) {
    return { note: `Done. ${copied.toLocaleString()} of ${copy.copies.toLocaleString()} copied.`, state: "done" };
  }
  if (copy.connected) return { note: `Ready. ${ticked.length} folders.`, state: "waiting" };
  return { note: "Not started. Connect first.", state: "none" };
}


/** A saved-file item's note in the step list. */
function itemNote(status: ItemStatus, site: string, size: string): { note: string; state?: StatusState } {
  switch (status.state) {
    case "saving":
      return { note: status.total > 0 ? `Saving, ${percent(status.done, status.total)}` : "Saving…", state: "progress" };
    case "paused":
      return { note: "Saving paused", state: "waiting" };
    case "failed":
      return { note: "Could not save", state: "failed" };
    case "saved":
      return { note: "File saved. Waiting on you.", state: "waiting" };
    case "imported":
      return { note: `Done. Imported in ${status.importedInto ?? site}.`, state: "done" };
    case "skipped":
      return { note: "Skipped", state: "skipped" };
    default:
      return { note: `Not started. ${size}.`, state: "none" };
  }
}
