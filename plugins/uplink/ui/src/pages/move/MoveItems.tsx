import { commands, unwrap, type MoveView } from "@freeorbit/plugin-client";
import { counted } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { CopyMail } from "./Copy.tsx";
import { IncludeTable, MoveItemStep, NeedsArchive } from "./MoveItemStep.tsx";
import { needsArchive } from "./moveSteps.ts";

type State = MoveView["state"];

/** What every item step needs from the Move page. */
interface ItemProps {
  state: State;
  provider: NonNullable<State["provider"]>;
  savedTo: string | null;
  site: string;
  busy: boolean;
  run: (action: () => Promise<MoveView>) => Promise<void>;
  onSave: () => void;
}

/** The Mail step: the IMAP copy when there is one, or the saved file and the provider's import. */
export function MailStep({
  state,
  provider,
  address,
  savedTo,
  site,
  busy,
  run,
  onSave,
}: ItemProps & { address: NonNullable<State["address"]> }) {
  if (state.copy) {
    return <CopyMail copy={state.copy} provider={provider} address={address} busy={busy} run={run} />;
  }
  if (needsArchive(state, state.mail)) {
    return <NeedsArchive item="mail" site={site} busy={busy} onSkip={() => undefined} />;
  }
  return (
    <MoveItemStep
      item="mail"
      status={state.mail}
      savedTo={savedTo}
      site={site}
      busy={busy}
      help={`This app cannot write to a ${site} mailbox. It saves your mail as one file, and ${site}'s own import reads it. Nothing in Gmail changes. Untick a folder to leave it out.`}
      helpTitle={`About bringing mail to ${site}`}
      choices={
        <IncludeTable
          label="Folders in the archive"
          head={["Folder", "Messages", "In the file"]}
          rows={state.folders}
          unit=""
          busy={busy}
          onToggle={(row) => void run(() => unwrap(commands.uplinkMoveChoose("folder", row.name, !row.included)))}
          footnote="A message with more than one folder stays in the file if any of them is ticked."
        />
      }
      saveLine={`Save your mail as one file. ${counted(state.messagesInFile, "message", "messages")}.`}
      outOfDate={state.mail.saved !== state.messagesInFile ? "The folders changed since this file was saved. Save it again so the file matches." : null}
      saveLabel="Save the mail file"
      canSave={state.messagesInFile > 0}
      openLine={`Open ${site}'s import, and choose to import from a file. Pick the file you saved.`}
      openLabel={`Open ${site}'s import page`}
      openUrl={provider.mailImport}
      doneLine={`Come back when ${site} says the import finished.`}
      doneLabel="I imported it"
      onSave={onSave}
      onMark={(next) => void run(() => unwrap(commands.uplinkMoveMark("mail", next)))}
      onResume={() => void run(async () => (await unwrap(commands.resumeJobs(PLUGIN)), unwrap(commands.uplinkMoveState())))}
    />
  );
}

/** The Contacts step: one vCard file and the provider's import. */
export function ContactsStep({ state, provider, savedTo, site, busy, run, onSave }: ItemProps) {
  if (needsArchive(state, state.contactsItem)) {
    return (
      <NeedsArchive
        item="contacts"
        site={site}
        busy={busy}
        onSkip={() => void run(() => unwrap(commands.uplinkMoveMark("contacts", "skipped")))}
      />
    );
  }
  return (
    <MoveItemStep
      item="contacts"
      status={state.contactsItem}
      savedTo={savedTo}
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
      onSave={onSave}
      onMark={(next) => void run(() => unwrap(commands.uplinkMoveMark("contacts", next)))}
    />
  );
}

/** The Calendar step: one iCal file per calendar and the provider's import. */
export function CalendarStep({ state, provider, savedTo, site, busy, run, onSave }: ItemProps) {
  if (needsArchive(state, state.calendar)) {
    return (
      <NeedsArchive
        item="calendar"
        site={site}
        busy={busy}
        onSkip={() => void run(() => unwrap(commands.uplinkMoveMark("calendar", "skipped")))}
      />
    );
  }
  const includedCalendars = state.calendars.filter((c) => c.included).length;
  return (
    <MoveItemStep
      item="calendar"
      status={state.calendar}
      savedTo={savedTo}
      site={site}
      busy={busy}
      helpTitle={`About bringing calendars to ${site}`}
      help={`Each calendar is saved as its own iCal file, and you import them in ${site}'s calendar. Gmail's calendars are not changed. Untick a calendar to leave it out, or skip calendars.`}
      canSkip
      choices={
        <IncludeTable
          label="Calendars in the archive"
          head={["Calendar", "Events", "In the files"]}
          rows={state.calendars}
          unit=" events"
          busy={busy}
          onToggle={(row) =>
            void run(() => unwrap(commands.uplinkMoveChoose("calendar", row.name, !row.included)))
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
      onSave={onSave}
      onMark={(next) => void run(() => unwrap(commands.uplinkMoveMark("calendar", next)))}
    />
  );
}
