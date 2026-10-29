import { useEffect, useState, type ReactNode } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";

import {
  commands,
  unwrap,
  type CheckRow,
  type Choice,
  type CopyView,
  type ItemState,
  type ItemStatus,
  type MoveItem,
  type MoveView,
} from "@dealphabet/plugin-client";
import { Button, Pill } from "@dealphabet/ui-kit";

import { StepHelp } from "../StepHelp.tsx";
import { percent } from "../format.ts";
import { CopyCheckRows, CopyMail, copyResult } from "./Copy.tsx";
import shell from "./Prepare.module.css";
import styles from "./Move.module.css";

const PLUGIN = "degoogle-gmail";

type StepId = MoveItem | "check" | "forward" | "filters";

const NAMES: Record<MoveItem, string> = { mail: "Mail", contacts: "Contacts", calendar: "Calendar" };

// gm-move-guided, gm-move-contacts, gm-move-calendar, gm-move-check (GM-07 to
// GM-10). The plugin saves files from the archive, and the user imports them
// with the provider's own import. The IMAP copy is chunk 14b.
export function Move() {
  const [view, setView] = useState<MoveView | null>(null);
  const [step, setStep] = useState<StepId>("mail");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let gone = false;
    let timer = 0;
    async function tick() {
      try {
        const next = await unwrap(commands.gmailMoveState());
        if (!gone) setView(next);
      } catch (err) {
        if (!gone) setError(err instanceof Error ? err.message : String(err));
      }
      if (!gone) timer = window.setTimeout(() => void tick(), 1000);
    }
    void unwrap(commands.gmailStartJourney()).catch(() => undefined);
    void tick();
    return () => {
      gone = true;
      window.clearTimeout(timer);
    };
  }, []);

  async function run(action: () => Promise<MoveView>) {
    setBusy(true);
    setError(null);
    try {
      setView(await action());
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function saveItem(item: MoveItem) {
    setError(null);
    const path =
      item === "calendar"
        ? await open({ directory: true, multiple: false, title: "Choose a folder for the calendar files" })
        : await save({
            title: item === "mail" ? "Save the mail file" : "Save the contacts file",
            defaultPath: item === "mail" ? "gmail-mail.mbox" : "contacts.vcf",
            filters:
              item === "mail"
                ? [{ name: "Mail file", extensions: ["mbox"] }]
                : [{ name: "vCard", extensions: ["vcf"] }],
          });
    if (typeof path !== "string") return;
    await run(() => unwrap(commands.gmailMoveSave(item, path)));
  }

  const state = view?.state;
  const provider = state?.provider;
  const site = provider?.siteName ?? "your provider";
  const address = state?.address;

  const header = (
    <>
      <div className={shell.crumb}>
        <a href={`#/plugins/${PLUGIN}`}>De-Google Gmail</a>
        <span> / </span>
        <span>Move</span>
      </div>
      <div className={shell.titleRow}>
        <h1 className={shell.title}>Move</h1>
        <Pill>{state?.checkDone ? "Checked" : "In progress"}</Pill>
      </div>
    </>
  );

  if (!state) {
    return (
      <div>
        {header}
        {error ? <p role="alert" className={shell.error}>{error}</p> : <p className={shell.lead}>Loading…</p>}
      </div>
    );
  }

  if (!state.ready || !provider || !address) {
    const need = !state.ready
      ? "Bring in your Takeout on Prepare first. The files are saved from it."
      : "Set up the new account on Prepare first, so the move knows where your mail goes.";
    return (
      <div>
        {header}
        <p className={shell.lead}>{need}</p>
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

  const steps: { id: StepId; title: string; note: string; accent?: boolean }[] = [
    {
      id: "mail",
      title: "Mail",
      ...(copy ? copyNote(copy) : itemNote(state.mail, site, `${state.messagesInFile.toLocaleString()} messages`)),
    },
    { id: "contacts", title: "Contacts", ...itemNote(state.contactsItem, site, counted(state.contacts, "contact")) },
    {
      id: "calendar",
      title: "Calendar",
      ...itemNote(state.calendar, site, counted(state.calendars.length, "calendar")),
    },
    {
      id: "check",
      title: "Check the copy",
      ...(state.checkDone
        ? { note: "Done", accent: true }
        : copyDiff
          ? { note: `${copyDiff.name} differs. Waiting on you.`, accent: true }
          : firstDiff
          ? { note: `${NAMES[firstDiff.item]} differs. Waiting on you.`, accent: true }
          : state.check.some((row) => row.result === "waiting" && !(copy && row.item === "mail"))
            ? { note: "Waiting on you", accent: true }
            : { note: "Ready after an import." }),
    },
    { id: "forward", title: "Forward new mail", note: "Not started. Can start now." },
    { id: "filters", title: "Filters and labels", note: "Not started." },
  ];

  return (
    <div>
      {header}
      <p className={shell.lead}>
        {copy
          ? `Copy mail, contacts and calendar to ${address}, check the copy, then forward new mail. Gmail is not changed.`
          : `Bring mail, contacts and calendar into ${address} with ${site}'s own import, check the counts, then forward new mail. Gmail is not changed.`}
      </p>
      <div className={shell.layout}>
        <div className={shell.steps}>
          {steps.map((item) => (
            <button
              key={item.id}
              type="button"
              className={step === item.id ? `${shell.step} ${shell.stepOpen}` : shell.step}
              onClick={() => setStep(item.id)}
            >
              <span className={shell.stepTitle}>{item.title}</span>
              <span className={item.accent ? `${shell.stepNote} ${shell.stepNoteAccent}` : shell.stepNote}>
                {item.note}
              </span>
            </button>
          ))}
        </div>
        <section className={shell.detail}>
          {step === "mail" && copy && (
            <CopyMail copy={copy} provider={provider} address={address} busy={busy} run={run} />
          )}
          {step === "mail" && !copy && (
            <Part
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
          {step === "contacts" && (
            <Part
              item="contacts"
              status={state.contactsItem}
              savedTo={view.contactsTo ?? null}
              site={site}
              busy={busy}
              helpTitle={`About bringing contacts to ${site}`}
              help={`Your contacts are saved as one vCard file, and you import it in ${site}'s contacts. Skip this if you do not want them moved. You can still go on.`}
              lead={`${counted(state.contacts, "contact")} in the archive.`}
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
          {step === "calendar" && (
            <Part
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
              saveLine={`Save ${counted(includedCalendars, "calendar")} as iCal files.`}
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
            <Check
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
          {(step === "forward" || step === "filters") && (
            <>
              <h2 className={styles.title}>{step === "forward" ? "Forward new mail" : "Filters and labels"}</h2>
              <p className={shell.intro}>This step comes in a later version.</p>
            </>
          )}
          {error && (
            <p role="alert" className={shell.error}>
              {error}
            </p>
          )}
        </section>
      </div>
    </div>
  );
}

function copyNote(copy: CopyView): { note: string; accent?: boolean } {
  const ticked = copy.folders.filter((f) => f.included);
  const copied = ticked.reduce((sum, f) => sum + f.copied, 0);
  const failed = ticked.filter((f) => f.state === "failed").length;
  if (copy.running) {
    const pct = copy.copies ? Math.round((copied / copy.copies) * 100) : 0;
    return { note: `Copying, ${pct}%.${failed ? ` ${failed} failed.` : ""}` };
  }
  if (copy.paused) return { note: "Copying paused" };
  if (failed) return { note: `${failed} ${failed === 1 ? "folder" : "folders"} failed. Retry it.`, accent: true };
  if (ticked.length > 0 && ticked.every((f) => f.state === "copied")) {
    return { note: `Done. ${copied.toLocaleString()} of ${copy.copies.toLocaleString()} copied.`, accent: true };
  }
  if (copy.connected) return { note: `Ready. ${ticked.length} folders.`, accent: true };
  return { note: "Not started. Connect first." };
}

function counted(n: number, one: string) {
  return `${n.toLocaleString()} ${n === 1 ? one : `${one}s`}`;
}

function itemNote(status: ItemStatus, site: string, size: string): { note: string; accent?: boolean } {
  switch (status.state) {
    case "saving":
      return { note: status.total > 0 ? `Saving, ${percent(status.done, status.total)}` : "Saving…" };
    case "paused":
      return { note: "Saving paused" };
    case "failed":
      return { note: "Could not save" };
    case "saved":
      return { note: "File saved. Waiting on you.", accent: true };
    case "imported":
      return { note: `Done. Imported in ${status.importedInto ?? site}.`, accent: true };
    case "skipped":
      return { note: "Skipped" };
    default:
      return { note: `Not started. ${size}.` };
  }
}

const PILL: Record<ItemState, string> = {
  "not-started": "Not started",
  saving: "Saving",
  paused: "Paused",
  failed: "Failed",
  saved: "Waiting on you",
  imported: "Done",
  skipped: "Skipped",
};

function Part(props: {
  item: MoveItem;
  status: ItemStatus;
  savedTo: string | null;
  site: string;
  busy: boolean;
  helpTitle: string;
  help: string;
  note?: string | null;
  lead?: string;
  choices?: ReactNode;
  canSkip?: boolean;
  saveLine: string;
  saveLabel: string;
  canSave: boolean;
  openLine: string;
  openLabel: string;
  openUrl: string;
  doneLine: string;
  doneLabel: string;
  footnote?: string;
  onSave: () => void;
  onMark: (state: ItemState) => void;
  onResume?: () => void;
}) {
  const { status } = props;
  const state = status.state;
  const hasFile = state === "saved" || state === "imported";
  const saving = state === "saving";
  if (state === "skipped") {
    return (
      <div className={styles.pane}>
        <div className={styles.head}>
          <h2 className={styles.title}>{NAMES[props.item]}</h2>
          <Pill>Skipped</Pill>
        </div>
        <p className={shell.intro}>
          You skipped {props.item === "calendar" ? "calendars" : NAMES[props.item].toLowerCase()}. The journey goes on
          without them, and Gmail keeps its copy.
        </p>
        <Button onClick={() => props.onMark("not-started")} disabled={props.busy}>
          Move them after all
        </Button>
      </div>
    );
  }
  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>{NAMES[props.item]}</h2>
        <Pill>{PILL[state]}</Pill>
        {props.canSkip && state !== "imported" && !saving && (
          <button type="button" className={styles.quietAction} onClick={() => props.onMark("skipped")} disabled={props.busy}>
            Skip {props.item === "contacts" ? "contacts" : "calendars"}
          </button>
        )}
      </div>
      <StepHelp stepId={`move.${props.item}`} title={props.helpTitle}>
        {props.help}
      </StepHelp>
      {props.note && <p className={styles.note}>{props.note}</p>}
      {props.lead && <p className={styles.lead}>{props.lead}</p>}
      {props.choices}
      <ol className={styles.steps}>
        <li className={styles.step}>
          <span className={styles.badge} aria-hidden="true">
            1
          </span>
          <div className={styles.body}>
            <p className={styles.line}>{props.saveLine}</p>
            {saving && (
              <p className={styles.quiet} role="status">
                {status.total > 0 ? `Saving… ${percent(status.done, status.total)}` : "Saving…"}
              </p>
            )}
            {state === "paused" && <p className={styles.quiet}>Saving paused. Resume carries on where it stopped.</p>}
            {state === "failed" && (
              <p className={styles.refusedLine} role="alert">
                <span className={styles.mark} aria-hidden="true">
                  !
                </span>
                {status.message || "The file could not be saved."} Save it again to retry.
              </p>
            )}
            {hasFile && (
              <p className={styles.done}>
                Saved {props.savedTo ? where(props.savedTo, props.item) : "the file"}.{" "}
                {savedCount(props.item, status.saved)}.
              </p>
            )}
            <div className={styles.row}>
              {state === "paused" && props.onResume ? (
                <Button variant="primary" onClick={props.onResume} disabled={props.busy}>
                  Resume
                </Button>
              ) : (
                <Button
                  variant={hasFile ? "quiet" : "primary"}
                  onClick={props.onSave}
                  disabled={props.busy || saving || !props.canSave}
                >
                  {hasFile ? "Save again" : props.saveLabel}
                </Button>
              )}
            </div>
          </div>
        </li>
        <li className={styles.step}>
          <span className={styles.badge} aria-hidden="true">
            2
          </span>
          <div className={styles.body}>
            <p className={styles.line}>{props.openLine}</p>
            <button
              type="button"
              className={styles.link}
              title={props.openUrl}
              onClick={() => void openUrl(props.openUrl)}
            >
              {props.openLabel}
              <span aria-hidden="true"> ↗</span>
            </button>
          </div>
        </li>
        <li className={styles.step}>
          <span className={styles.badge} aria-hidden="true">
            3
          </span>
          <div className={styles.body}>
            <p className={styles.line}>{props.doneLine}</p>
            <div className={styles.row}>
              {state === "imported" ? (
                <span className={styles.done}>
                  Done. You said the import into {props.status.importedInto ?? props.site} finished.
                </span>
              ) : (
                <Button
                  variant={state === "saved" ? "primary" : "quiet"}
                  onClick={() => props.onMark("imported")}
                  disabled={props.busy || state !== "saved"}
                >
                  {props.doneLabel}
                </Button>
              )}
            </div>
          </div>
        </li>
      </ol>
      {props.footnote && <p className={styles.footnote}>{props.footnote}</p>}
    </div>
  );
}

function where(path: string, item: MoveItem) {
  const parts = path.split(/[\\/]/).filter(Boolean);
  if (item === "calendar") return `the files in ${parts[parts.length - 1] ?? path}`;
  const name = parts[parts.length - 1] ?? path;
  const folder = parts[parts.length - 2];
  return folder ? `${name} in ${folder}` : name;
}

function savedCount(item: MoveItem, n: number) {
  if (item === "mail") return counted(n, "message");
  if (item === "contacts") return counted(n, "contact");
  return counted(n, "event");
}

function Choices({
  label,
  head,
  rows,
  unit,
  busy,
  onToggle,
  footnote,
}: {
  label: string;
  head: [string, string, string];
  rows: Choice[];
  unit: string;
  busy: boolean;
  onToggle: (row: Choice) => void;
  footnote?: string;
}) {
  return (
    <>
      <div className={styles.label}>{label}</div>
      <div className={styles.choices}>
        <div className={`${styles.choice} ${styles.choiceHead}`}>
          <span />
          <span>{head[0]}</span>
          <span>{head[1]}</span>
          <span>{head[2]}</span>
        </div>
        {rows.map((row) => (
          <label key={row.name} className={row.included ? styles.choice : `${styles.choice} ${styles.off}`}>
            <input type="checkbox" checked={row.included} disabled={busy} onChange={() => onToggle(row)} />
            <span className={styles.choiceName}>{row.name}</span>
            <span>
              {row.count.toLocaleString()}
              {unit}
            </span>
            <span>{row.included ? "Included" : "Left out"}</span>
          </label>
        ))}
      </div>
      {footnote && <p className={styles.quiet}>{footnote}</p>}
    </>
  );
}

function Check({
  rows,
  copy,
  site,
  busy,
  onCount,
  onAccept,
  onBack,
  onCountAgain,
  onRetry,
  onAcceptFolder,
}: {
  rows: CheckRow[];
  copy: CopyView | null;
  site: string;
  busy: boolean;
  onCount: (item: MoveItem, count: number | null) => void;
  onAccept: (item: MoveItem) => void;
  onBack: (item: MoveItem) => void;
  onCountAgain: () => void;
  onRetry: () => void;
  onAcceptFolder: (name: string) => void;
}) {
  const open = rows.filter((row) => row.result === "differs" && !row.accepted);
  const openFolders = (copy?.folders ?? []).filter(
    (f) => f.included && f.state === "copied" && f.counted != null && f.counted !== f.count && !f.accepted,
  );
  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Check the copy</h2>
        <Pill>
          {open.length > 0 || openFolders.length > 0 || rows.some((r) => r.result === "waiting")
            ? "Waiting on you"
            : "In progress"}
        </Pill>
        {copy && (
          <span className={styles.headAction}>
            <Button onClick={onCountAgain} disabled={busy || copy.running}>
              Count again
            </Button>
          </span>
        )}
      </div>
      <StepHelp stepId="move.check" title="About checking the copy">
        {copy
          ? `Each folder is counted in the archive and in the new mailbox, which this app reads. Counts can differ when ${site} turns away a message, or when mail already sat in that folder. Contacts and calendars are files you import, so you type their count.`
          : `The Gmail side is counted from the file this app saved. This app cannot read ${site}, so you type the count ${site} shows. Counts can differ when an import leaves out a message it cannot read, or merges two copies of one message.`}
      </StepHelp>
      <table className={styles.table}>
        <thead>
          <tr>
            <th>What</th>
            <th>{copy ? "In the archive" : "Saved from Gmail"}</th>
            <th>In {new Set(rows.map((row) => row.providerName ?? site)).size > 1 ? "the new provider" : (rows.find((row) => row.providerName)?.providerName ?? site)}</th>
            <th>Result</th>
          </tr>
        </thead>
        <tbody>
          {copy && <CopyCheckRows copy={copy} site={site} />}
          {rows.map((row) => {
            const saved = row.saved ?? null;
            return (
            <tr key={row.item} className={saved === null ? styles.muted : undefined}>
              <td className={styles.strong}>{NAMES[row.item]}</td>
              <td>{saved === null ? (row.skipped ? "Skipped" : "Not saved yet") : savedCount(row.item, saved)}</td>
              <td>
                {saved === null ? (
                  "Not counted"
                ) : (
                  <CountField
                    key={`${row.item}-${row.typed ?? ""}`}
                    label={`${NAMES[row.item]} count in ${row.providerName ?? site}`}
                    value={row.typed ?? null}
                    busy={busy}
                    onCommit={(n) => onCount(row.item, n)}
                  />
                )}
              </td>
              <td className={row.result === "same" ? styles.same : undefined}>
                {result(row, row.providerName ?? site)}
              </td>
            </tr>
            );
          })}
        </tbody>
      </table>
      {openFolders.map((folder) => (
        <div key={folder.name} className={styles.diff}>
          <div className={styles.strong}>
            {folder.name}: {copyResult(folder, site).replace(/\.$/, "")}
          </div>
          <p className={styles.quiet}>
            {folder.turnedAway > 0 ? `${folder.message} ` : ""}Retry copies only what is missing, or accept the
            difference and go on.
          </p>
          <div className={styles.row}>
            <Button onClick={onRetry} disabled={busy || copy?.running}>
              Retry the folder
            </Button>
            <Button variant="primary" onClick={() => onAcceptFolder(folder.name)} disabled={busy}>
              Accept and continue
            </Button>
          </div>
        </div>
      ))}
      {open.map((row) => {
        const diff = (row.typed ?? 0) - (row.saved ?? 0);
        return (
          <div key={row.item} className={styles.diff}>
            <div className={styles.strong}>
              {NAMES[row.item]}: {Math.abs(diff).toLocaleString()} {diff < 0 ? "fewer" : "more"} in{" "}
              {row.providerName ?? site}
            </div>
            <p className={styles.quiet}>
              Import the file again to retry, or accept the difference and go on. The check stays open until you
              choose.
            </p>
            <div className={styles.row}>
              <Button onClick={() => onBack(row.item)}>Back to {NAMES[row.item]}</Button>
              <Button variant="primary" onClick={() => onAccept(row.item)} disabled={busy}>
                Accept and continue
              </Button>
            </div>
          </div>
        );
      })}
      <p className={styles.footnote}>
        {copy
          ? `Type the contact and calendar totals ${site} shows once you have imported those files.`
          : `Type the totals ${site} shows once its import has finished.`}
      </p>
    </div>
  );
}

function result(row: CheckRow, site: string) {
  switch (row.result) {
    case "same":
      return "Same.";
    case "waiting":
      return "Type the count.";
    case "differs": {
      const diff = (row.typed ?? 0) - (row.saved ?? 0);
      const text = `${Math.abs(diff).toLocaleString()} ${diff < 0 ? "fewer" : "more"} in ${site}.`;
      return row.accepted ? `${text} Accepted.` : text;
    }
    default:
      return row.skipped ? "Skipped." : "Not counted.";
  }
}

function CountField({
  label,
  value,
  busy,
  onCommit,
}: {
  label: string;
  value: number | null;
  busy: boolean;
  onCommit: (n: number | null) => void;
}) {
  const [text, setText] = useState(value === null ? "" : String(value));
  function commit() {
    const cleaned = text.replace(/[\s,.]/g, "");
    if (cleaned === "") {
      if (value !== null) onCommit(null);
      return;
    }
    if (!/^\d+$/.test(cleaned)) return;
    const n = Number(cleaned);
    if (n !== value) onCommit(n);
  }
  return (
    <input
      className={styles.count}
      aria-label={label}
      inputMode="numeric"
      value={text}
      disabled={busy}
      onChange={(event) => setText(event.target.value)}
      onBlur={commit}
      onKeyDown={(event) => {
        if (event.key === "Enter") commit();
      }}
    />
  );
}
