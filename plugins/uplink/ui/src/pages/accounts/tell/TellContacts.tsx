import { memo, useCallback, useMemo, type ReactNode } from "react";

import {
  commands,
  openPart,
  openWebAddress,
  unwrap,
  type Person as TellPerson,
  type Tell,
} from "@freeorbit/plugin-client";
import { Button, Checkbox, counted, ErrorLine, Icon, LoadFailed, NumberedStep, NumberedSteps, Panel, PinnedFoot, Placeholder, SectionLabel, SplitPanes, TextArea, TextField, WindowedRows } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../../plugin.ts";
import { StepHelp } from "../../../parts/StepHelp.tsx";
import { sameRow } from "../../../parts/sameRow.ts";
import { messageRefused, searchPeople, tellHelp, tellPeople } from "./tellParts.ts";
import { ConfirmSend, Results } from "./TellResults.tsx";
import { useTell } from "./useTell.ts";
import styles from "./TellContacts.module.css";

/** A pick by address, or everyone with an address when `emails` is null (D-GM-182). */
type Pick = (emails: string[] | null, picked: boolean) => void;

// gm-accounts-tell, gm-accounts-tell-confirm, gm-accounts-tell-sent,
// gm-accounts-tell-guided (GM-19, GM-20). Nothing is sent before the user
// confirms, and nothing goes anywhere but their own new mailbox.
export function TellContacts() {
  const flow = useTell();
  const { tell, busy, error, loadError, run, retry, send } = flow;
  // Worked out once a read, not on each keystroke in the message (PERF-065).
  const people = useMemo(() => (tell ? tellPeople(tell) : null), [tell]);

  if (!tell) {
    if (!loadError) return <Placeholder state="loading">Loading your contacts…</Placeholder>;
    return <LoadFailed title="Could not load your contacts" error={loadError} onRetry={retry} />;
  }

  const archive = archiveFirst(tell);
  if (archive || !people) return archive;

  const site = tell.siteName ?? "your provider";
  const from = tell.newAddress ?? "your new address";
  const guided = !tell.canSend && !tell.needsSignIn;

  if (flow.showResults && !tell.sending) {
    return <Results tell={tell} busy={busy} error={error} loadError={loadError} onRetry={() => flow.setConfirming(true)} onBack={() => flow.setShowResults(false)} confirming={flow.confirming} onConfirm={send} onCancel={() => flow.setConfirming(false)} />;
  }

  return (
    <div className={styles.tab}>
      <StepHelp stepId="accounts.tell" title="About telling your contacts">
        {tellHelp(guided, site, from)}
      </StepHelp>
      {tell.needsSignIn && (
        <div className={styles.goFirst}>
          <GoFirst title="Connect to your new mailbox first" part="move" label="Go to Move">
            This app sends from {from} with the sign-in you set on Move. Connect there, then come back.
          </GoFirst>
        </div>
      )}
      <SplitPanes
        pane={{ id: "uplink.tell", label: "Resize the list of who to tell" }}
        className={styles.layout}
        start={
          <PickList
            tell={tell}
            pickable={people.withEmail.length}
            picked={people.picked.length}
            noEmail={people.noEmail}
            busy={busy}
            search={flow.search}
            onSearch={flow.setSearch}
            onPick={flow.pick}
          />
        }
        end={
          <Panel className={styles.message}>
            {/* The send buttons stay at the panel's foot; only the message scrolls above them (Q-149). */}
            <PinnedFoot
              foot={
                <>
                  <SendActions
                    tell={tell}
                    guided={guided}
                    site={site}
                    from={from}
                    picked={people.picked.length}
                    pending={people.pending}
                    subject={flow.subject}
                    body={flow.body}
                    copied={flow.copied}
                    busy={busy}
                    onCopy={flow.copy}
                    onTold={flow.markTold}
                    onConfirm={() => flow.setConfirming(true)}
                    onResults={() => flow.setShowResults(true)}
                    finish={
                      <>
                        <Button disabled={busy} onClick={() => void run(() => unwrap(commands.uplinkTellFinishWithout()))}>
                          Finish without telling anyone
                        </Button>
                        {tell.nobody && <span className={styles.done}>Done. You chose to tell nobody.</span>}
                      </>
                    }
                  />
                  {/* Why the last send stopped, an action's error, and a failed read, each in its own line (ERR-085, ERR-086). */}
                  <ErrorLine text={tell.problem} className={styles.error} />
                  <ErrorLine text={error} className={styles.error} />
                  <ErrorLine text={loadError} className={styles.error} />
                </>
              }
            >
              <div className={styles.messageMiddle}>
                <MessageBox
                  drafted={tell.drafted}
                  addresses={Boolean(tell.oldAddress && tell.newAddress)}
                  canDraft={flow.canDraft}
                  drafting={flow.drafting}
                  whereDraftGoes={flow.whereDraftGoes}
                  busy={busy}
                  subject={flow.subject}
                  body={flow.body}
                  onSubject={flow.setSubject}
                  onBody={flow.setBody}
                  onSave={flow.saveMessage}
                  onDraft={flow.draft}
                  onBackToTemplate={flow.backToTemplate}
                />
              </div>
            </PinnedFoot>
          </Panel>
        }
      />
      {flow.confirming && (
        <ConfirmSend tell={tell} to={people.pending} subject={flow.subject} busy={busy} onConfirm={send} onCancel={() => flow.setConfirming(false)} />
      )}
    </div>
  );
}

/** The box in place of the tab when the archive has no contacts to list: read again, or bring in a Takeout. */
function archiveFirst(tell: Tell): ReactNode {
  if (tell.needsReread) {
    return (
      <GoFirst title="Read the archive again to list your contacts" part="prepare" label="Go to Prepare">
        This archive was read before contacts were kept for this step. Reading it again on Prepare lists them here.
      </GoFirst>
    );
  }
  if (tell.contactsNeedArchive) {
    return (
      <GoFirst title="Contacts come with a Takeout archive" part="prepare" label="Go to Prepare">
        Gmail over IMAP gives mail only. Bring in a Takeout archive on Prepare to list your contacts here.
      </GoFirst>
    );
  }
  return null;
}

/** What is missing before this tab can work, with the button to the part that has it. */
function GoFirst({ title, part, label, children }: { title: string; part: "prepare" | "move"; label: string; children: ReactNode }) {
  return (
    <Placeholder
      state="empty"
      icon="contacts"
      title={title}
      action={
        <Button variant="primary" onClick={() => openPart(PLUGIN, part)}>
          {label}
        </Button>
      }
    >
      {children}
    </Placeholder>
  );
}

/**
 * Who to tell: the search, pick all or none, and a row per contact. Its props
 * hold still while the message is typed, so typing does not redraw the list (PERF-065).
 */
const PickList = memo(function PickList({
  tell,
  pickable,
  picked,
  noEmail,
  busy,
  search,
  onSearch,
  onPick,
}: {
  tell: Tell;
  pickable: number;
  picked: number;
  noEmail: number;
  busy: boolean;
  search: string;
  onSearch: (text: string) => void;
  onPick: Pick;
}) {
  const shown = useMemo(() => searchPeople(tell.people, search), [tell, search]);
  // One handler for every row, so a re-read redraws only the rows that changed (PERF-030).
  const pickOne = useCallback((email: string, on: boolean) => onPick([email], on), [onPick]);
  return (
    <section className={styles.people}>
      <div className={styles.listHead}>
        <SectionLabel as="span" flush>Who to tell</SectionLabel>
        <span className={`${styles.quiet} ${styles.push}`}>
          {picked} of {pickable} picked
        </span>
      </div>
      <TextField
        aria-label="Search contacts"
        placeholder={`Search ${tell.people.length} contacts`}
        value={search}
        onChange={(event) => onSearch(event.target.value)}
      />
      <div className={styles.pickRow}>
        <Button variant="text" size="small" disabled={busy} onClick={() => onPick(null, true)}>
          Pick all
        </Button>
        <Button variant="text" size="small" disabled={busy} onClick={() => onPick(null, false)}>
          Pick none
        </Button>
        <span className={styles.hint}>From the contacts in your archive</span>
      </div>
      {tell.countNote && <p className={styles.quiet}>{tell.countNote}</p>}
      {/* Only the rows in view are built, so 5,000 contacts cost a screenful (gap 46, D-DS-138). */}
      <WindowedRows
        className={styles.rows}
        items={shown}
        rowKey={(entry) => entry.key}
        estimate={56}
        renderRow={(entry) => <PersonRow person={entry.person} onPick={pickOne} />}
        empty={<p className={`${styles.quiet} ${styles.empty}`}>No contacts match.</p>}
      />
      {noEmail > 0 && (
        <p className={styles.hint}>
          {counted(noEmail, "contact has", "contacts have")} no email address and cannot be told.
        </p>
      )}
      <p className={styles.hint}>
        Your contacts stay on this computer. Nothing is sent anywhere except the messages you choose to send, and
        there is no telemetry.
      </p>
    </section>
  );
});

/** The subject and message, saved when the user leaves a field, and the assistant's draft button. */
function MessageBox({
  drafted,
  addresses,
  canDraft,
  drafting,
  whereDraftGoes,
  busy,
  subject,
  body,
  onSubject,
  onBody,
  onSave,
  onDraft,
  onBackToTemplate,
}: {
  drafted: boolean;
  addresses: boolean;
  canDraft: boolean;
  drafting: boolean;
  whereDraftGoes: string;
  busy: boolean;
  subject: string;
  body: string;
  onSubject: (subject: string) => void;
  onBody: (body: string) => void;
  onSave: () => void;
  onDraft: () => void;
  onBackToTemplate: () => void;
}) {
  return (
    <>
      <SectionLabel flush>The message</SectionLabel>
      <label className={styles.fieldLabel} htmlFor="tell-subject">
        Subject
      </label>
      <TextField
        id="tell-subject"
        value={subject}
        onChange={(event) => onSubject(event.target.value)}
        onBlur={onSave}
      />
      <div className={styles.bodyHead}>
        <label className={styles.fieldLabel} htmlFor="tell-body">
          Message
        </label>
        {canDraft &&
          (drafted ? (
            <Button variant="text" size="small" disabled={busy || drafting} onClick={onBackToTemplate}>
              Back to the template
            </Button>
          ) : (
            <Button size="small" disabled={busy || drafting || !addresses} onClick={onDraft}>
              {drafting ? "Drafting…" : "Draft with the assistant"}
            </Button>
          ))}
      </div>
      <TextArea
        id="tell-body"
        className={styles.body}
        value={body}
        readOnly={drafting}
        onChange={(event) => onBody(event.target.value)}
        onBlur={onSave}
      />
      <p className={styles.hint}>
        {canDraft && drafted
          ? "Drafted by the assistant. Check it, above all both addresses, and change anything before it is sent. Nothing is sent until you confirm."
          : `Your old and new addresses are filled in. Change anything before it is sent.${canDraft && whereDraftGoes ? ` ${whereDraftGoes}` : ""}`}
      </p>
    </>
  );
}

/** What comes after the message: the send button, the guided steps, or that it is done. */
function SendActions({
  tell,
  guided,
  site,
  from,
  picked,
  pending,
  subject,
  body,
  copied,
  busy,
  onCopy,
  onTold,
  onConfirm,
  onResults,
  finish,
}: {
  tell: Tell;
  guided: boolean;
  site: string;
  from: string;
  picked: number;
  pending: TellPerson[];
  subject: string;
  body: string;
  copied: string | null;
  busy: boolean;
  onCopy: (label: string, text: string) => Promise<void>;
  onTold: () => void;
  onConfirm: () => void;
  onResults: () => void;
  /** Finish without telling anyone, beside Send as the frames draw it (Q-133). */
  finish: ReactNode;
}) {
  const noneLeft = pending.length === 0 && picked > 0;
  const finishRow = <div className={styles.row}>{finish}</div>;
  if (guided && noneLeft) {
    return (
      <>
        <p className={styles.done}>
          Done. You said you told {counted(picked, "person", "people")}. Pick more to tell them too.
        </p>
        {finishRow}
      </>
    );
  }
  if (guided) {
    return (
      <>
        <GuidedSteps
        tell={tell}
        site={site}
        pending={pending}
        subject={subject}
        body={body}
        copied={copied}
        busy={busy}
        onCopy={onCopy}
        onTold={onTold}
        />
        {finishRow}
      </>
    );
  }
  if (noneLeft && !tell.sending) {
    return (
      <div className={styles.row}>
        <span className={styles.done}>
          Done. Sent to {counted(picked, "person", "people")} from {from}. Pick more to tell them too.
        </span>
        <Button onClick={onResults}>See who was sent</Button>
        {finish}
      </div>
    );
  }
  const refused = messageRefused(subject, body);
  return (
    <>
      <div className={styles.row}>
        <Button variant="primary" disabled={busy || !tell.canSend || pending.length === 0 || refused !== null} onClick={onConfirm}>
          {tell.sending ? "Sending…" : `Send to ${counted(pending.length, "person", "people")}`}
        </Button>
        {finish}
      </div>
      {refused && <p className={styles.quiet}>{refused}</p>}
    </>
  );
}

/** The four steps for a provider this app cannot send from: the user sends at the provider. */
function GuidedSteps({
  tell,
  site,
  pending,
  subject,
  body,
  copied,
  busy,
  onCopy,
  onTold,
}: {
  tell: Tell;
  site: string;
  pending: TellPerson[];
  subject: string;
  body: string;
  copied: string | null;
  busy: boolean;
  onCopy: (label: string, text: string) => Promise<void>;
  onTold: () => void;
}) {
  return (
    <NumberedSteps className={styles.steps}>
      <NumberedStep number={1} inline>
        <Button size="small" disabled={!tell.composeUrl} onClick={() => tell.composeUrl && void openWebAddress(tell.composeUrl)}>
          Open {site}'s new message
          <Icon name="external" size="small" />
        </Button>
        <span className={styles.hint}>at {site}</span>
      </NumberedStep>
      <NumberedStep number={2} inline>
        <Button size="small" disabled={pending.length === 0} onClick={() => void onCopy("addresses", pending.map((p) => p.email).join(", "))}>
          {copied === "addresses" ? "Copied" : "Copy the addresses"}
        </Button>
        <span className={styles.hint}>paste all {pending.length} into Bcc, so people do not see each other</span>
      </NumberedStep>
      <NumberedStep number={3} inline>
        <Button size="small" onClick={() => void onCopy("subject", subject)}>{copied === "subject" ? "Copied" : "Copy the subject"}</Button>
        <Button size="small" onClick={() => void onCopy("message", body)}>{copied === "message" ? "Copied" : "Copy the message"}</Button>
        <span className={styles.hint}>paste them, then send at {site}</span>
      </NumberedStep>
      <NumberedStep number={4} inline>
        <Button variant="primary" size="small" disabled={busy || pending.length === 0} onClick={onTold}>
          I sent it to {counted(pending.length, "person", "people")}
        </Button>
        <span className={styles.hint}>when it is sent</span>
      </NumberedStep>
    </NumberedSteps>
  );
}

type PersonRowProps = { person: TellPerson; onPick: (email: string, picked: boolean) => void };

/**
 * One contact. Each read sends new objects, so a row compares what it shows
 * (PERF-030). It takes no busy flag, which redrew every row twice a tick (PERF-063).
 */
const PersonRow = memo(function PersonRow({ person, onPick }: PersonRowProps) {
  const onToggle = () => person.email && onPick(person.email, !person.picked);
  const tag = person.outcome === "sent" ? "Sent" : person.outcome === "told" ? "Told" : person.outcome === "failed" ? "Failed" : null;
  return (
    <label className={person.email ? styles.person : `${styles.person} ${styles.off}`}>
      <Checkbox checked={person.picked} disabled={!person.email} onChange={onToggle} />
      <span className={styles.who}>
        <span className={styles.strong}>{person.name}</span>
        <span className={styles.hint}>{person.email ?? "No email address"}</span>
      </span>
      {tag && <span className={tag === "Failed" ? styles.hint : styles.done}>{tag}</span>}
    </label>
  );
}, samePersonRow);

function samePersonRow(a: PersonRowProps, b: PersonRowProps): boolean {
  return a.onPick === b.onPick && sameRow(a.person, b.person);
}
