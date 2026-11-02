import { useEffect, useMemo, useRef, useState } from "react";

import {
  commands,
  DRAFT_ACTION,
  errorText,
  openWebAddress,
  type Person as TellPerson,
  type Tell,
  unwrap,
  useAction,
  useAssistantActions,
  usePolled,
} from "@dealphabet/plugin-client";
import { Button, ConfirmDialog, ErrorLine, Icon, Pill } from "@dealphabet/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { StepHelp } from "../../StepHelp.tsx";
import styles from "./TellContacts.module.css";

/** SMTP with implicit TLS. A loopback test server is plain SMTP on 3025. */
const SMTP_PORT = 465;

/** Says what a draft uses and where it goes, as the panel does for a question (GM-30). */
function draftLine(onThisComputer: boolean, server: string | null, encrypted: boolean): string {
  if (onThisComputer) return "A draft uses only your two addresses and this message, and runs on this computer.";
  return `A draft sends only your two addresses and this message to ${server}${encrypted ? "" : ", not encrypted"}.`;
}

/** The tab label's status, such as "12 picked" or "10 of 12 sent". */
export function tellStatus(tell: Tell | null): string {
  if (!tell) return "";
  const picked = tell.people.filter((p) => p.picked);
  const sent = picked.filter((p) => p.outcome === "sent" || p.outcome === "told").length;
  if (tell.nobody) return "Done";
  if (picked.length === 0) return "Not started";
  if (sent > 0) return `${sent} of ${picked.length} sent`;
  return `${picked.length} picked`;
}

// gm-accounts-tell, gm-accounts-tell-confirm, gm-accounts-tell-sent,
// gm-accounts-tell-guided (GM-19, GM-20). Nothing is sent before the user
// confirms, and nothing goes anywhere but their own new mailbox.
export function TellContacts({ onChange }: { onChange: (tell: Tell) => void }) {
  const [tell, setTell] = useState<Tell | null>(null);
  const { busy, error, setError, run: act } = useAction();
  const [confirming, setConfirming] = useState(false);
  const [showResults, setShowResults] = useState(false);
  const [search, setSearch] = useState("");
  const [subject, setSubject] = useState<string | null>(null);
  const [body, setBody] = useState<string | null>(null);
  const [copied, setCopied] = useState<string | null>(null);
  const canDraft = useAssistantActions(PLUGIN).includes(DRAFT_ACTION);
  const [drafting, setDrafting] = useState(false);
  const [whereDraftGoes, setWhereDraftGoes] = useState("");
  const taking = useRef(false);

  useEffect(() => {
    if (!canDraft) return;
    void unwrap(commands.assistantPanel(PLUGIN))
      .then((panel) => setWhereDraftGoes(draftLine(panel.onThisComputer, panel.server, panel.encrypted)))
      .catch(() => setWhereDraftGoes(""));
  }, [canDraft]);

  // The draft takes the box only when it is whole, even if the user left the
  // tab while it was written. Then the body is the user's to edit (GM-30).
  usePolled(() => unwrap(commands.assistantDraft(PLUGIN)), (last) => (last?.running ? 500 : 3000), {
    onData: (draft) => {
      setDrafting(draft.running);
      if (taking.current || (!draft.text && !draft.problem)) return;
      taking.current = true;
      void act(async () => {
        try {
          if (draft.text) {
            update(await unwrap(commands.gmailTellUseDraft(draft.text)));
            setBody(null);
          } else {
            setError(draft.problem);
          }
          await unwrap(commands.clearAssistantDraft(PLUGIN));
        } finally {
          taking.current = false;
        }
      });
    },
  }, canDraft);

  function update(next: Tell) {
    setTell(next);
    onChange(next);
  }

  usePolled(() => unwrap(commands.gmailTellState()), (last) => (last?.sending ? 700 : 3000), {
    onData: (next) => {
      update(next);
      if (next.people.some((p) => p.picked && p.outcome === "failed")) setShowResults(true);
    },
    onError: (err) => setError(errorText(err)),
  });

  const run = (action: () => Promise<Tell>) => act(async () => update(await action()));

  const shown = useMemo(() => {
    const want = search.trim().toLowerCase();
    if (!tell) return [];
    if (!want) return tell.people;
    return tell.people.filter(
      (p) => p.name.toLowerCase().includes(want) || (p.email ?? "").toLowerCase().includes(want),
    );
  }, [tell, search]);

  if (!tell) {
    return error ? <ErrorLine text={error} className={styles.error} /> : <p className={styles.quiet}>Loading…</p>;
  }

  if (tell.needsReread) {
    return (
      <div className={styles.box}>
        <div className={styles.strong}>Read the archive again to list your contacts</div>
        <p className={styles.quiet}>
          This archive was read before contacts were kept for this step. Reading it again on Prepare lists them here.
        </p>
        <div className={styles.row}>
          <Button onClick={() => (window.location.hash = `#/plugins/${PLUGIN}/prepare`)}>Go to Prepare</Button>
        </div>
      </div>
    );
  }

  const site = tell.siteName ?? "your provider";
  const from = tell.newAddress ?? "your new address";
  const withEmail = tell.people.filter((p) => p.email);
  const picked = withEmail.filter((p) => p.picked);
  const pending = picked.filter((p) => p.outcome !== "sent" && p.outcome !== "told");
  const noEmail = tell.people.length - withEmail.length;
  const subjectNow = subject ?? tell.subject;
  const bodyNow = body ?? tell.body;
  const guided = !tell.canSend && !tell.needsSignIn;

  function saveMessage() {
    if (subject === null && body === null) return;
    void run(() => unwrap(commands.gmailTellMessage(subjectNow, bodyNow)));
  }

  const draft = () =>
    void act(async () => {
      update(await unwrap(commands.gmailTellMessage(subjectNow, bodyNow)));
      setBody(null);
      await unwrap(commands.startAssistantDraft(PLUGIN, DRAFT_ACTION));
      setDrafting(true);
    });

  const backToTemplate = () =>
    void act(async () => {
      update(await unwrap(commands.gmailTellUseTemplate()));
      setBody(null);
    });

  async function copy(label: string, text: string) {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(label);
      window.setTimeout(() => setCopied(null), 2000);
    } catch {
      setError("Could not copy. Select the text and copy it yourself.");
    }
  }

  const help = guided
    ? `This app cannot send from ${site}. Pick who to tell and edit the message, then copy both into a new message at ${site} and send it there. Nothing is sent from here.`
    : `Pick who to tell, and edit the message. This app sends one message to each person from ${from}, and only after you confirm. You can tell nobody and still finish.`;

  if (showResults && !tell.sending) {
    return <Results tell={tell} busy={busy} onRetry={() => setConfirming(true)} onBack={() => setShowResults(false)} confirming={confirming} onConfirm={send} onCancel={() => setConfirming(false)} />;
  }

  function send() {
    if (!tell?.server) return;
    setConfirming(false);
    setShowResults(true);
    void run(() => unwrap(commands.gmailTellSend(tell.server!, SMTP_PORT)));
  }

  return (
    <div>
      <StepHelp stepId="accounts.tell" title="About telling your contacts">
        {help}
      </StepHelp>
      {tell.needsSignIn && (
        <div className={styles.box}>
          <div className={styles.strong}>Connect to your new mailbox first</div>
          <p className={styles.quiet}>
            This app sends from {from} with the sign-in you set on Move. Connect there, then come back.
          </p>
          <div className={styles.row}>
            <Button onClick={() => (window.location.hash = `#/plugins/${PLUGIN}/move`)}>Go to Move</Button>
          </div>
        </div>
      )}
      <div className={styles.layout}>
        <section className={styles.people}>
          <div className={styles.listHead}>
            <span className={styles.label}>Who to tell</span>
            <span className={styles.quiet}>
              {picked.length} of {withEmail.length} picked
            </span>
          </div>
          <input
            className={styles.input}
            aria-label="Search contacts"
            placeholder={`Search ${tell.people.length} contacts`}
            value={search}
            onChange={(event) => setSearch(event.target.value)}
          />
          <div className={styles.pickRow}>
            <button type="button" className={styles.link} disabled={busy} onClick={() => void run(() => unwrap(commands.gmailTellPick([], true, true)))}>
              Pick all
            </button>
            <button type="button" className={styles.link} disabled={busy} onClick={() => void run(() => unwrap(commands.gmailTellPick([], false, true)))}>
              Pick none
            </button>
            <span className={styles.hint}>From the contacts in your archive</span>
          </div>
          <div className={styles.rows}>
            {shown.length === 0 && <p className={styles.quiet}>No contacts match.</p>}
            {shown.map((person, n) => (
              <PersonRow
                key={`${person.email ?? person.name}-${n}`}
                person={person}
                busy={busy}
                onToggle={() =>
                  person.email && void run(() => unwrap(commands.gmailTellPick([person.email!], !person.picked, false)))
                }
              />
            ))}
          </div>
          {noEmail > 0 && (
            <p className={styles.hint}>
              {noEmail} {noEmail === 1 ? "contact has" : "contacts have"} no email address and cannot be told.
            </p>
          )}
          <p className={styles.hint}>
            Your contacts stay on this computer. Nothing is sent anywhere except the messages you choose to send, and
            there is no telemetry.
          </p>
        </section>
        <section className={styles.message}>
          <div className={styles.label}>The message</div>
          <label className={styles.fieldLabel} htmlFor="tell-subject">
            Subject
          </label>
          <input
            id="tell-subject"
            className={styles.input}
            value={subjectNow}
            onChange={(event) => setSubject(event.target.value)}
            onBlur={saveMessage}
          />
          <div className={styles.bodyHead}>
            <label className={styles.fieldLabel} htmlFor="tell-body">
              Message
            </label>
            {canDraft &&
              (tell.drafted ? (
                <button type="button" className={styles.link} disabled={busy || drafting} onClick={backToTemplate}>
                  Back to the template
                </button>
              ) : (
                <Button disabled={busy || drafting || !tell.oldAddress || !tell.newAddress} onClick={draft}>
                  {drafting ? "Drafting…" : "Draft with the assistant"}
                </Button>
              ))}
          </div>
          <textarea
            id="tell-body"
            className={styles.body}
            value={bodyNow}
            readOnly={drafting}
            onChange={(event) => setBody(event.target.value)}
            onBlur={saveMessage}
          />
          <p className={styles.hint}>
            {canDraft && tell.drafted
              ? "Drafted by the assistant. Check it, above all both addresses, and change anything before it is sent. Nothing is sent until you confirm."
              : `Your old and new addresses are filled in. Change anything before it is sent.${canDraft && whereDraftGoes ? ` ${whereDraftGoes}` : ""}`}
          </p>
          {guided && pending.length === 0 && picked.length > 0 ? (
            <p className={styles.done}>
              Done. You said you told {picked.length} {picked.length === 1 ? "person" : "people"}. Pick more to tell them
              too.
            </p>
          ) : guided ? (
            <ol className={styles.steps}>
              <li>
                <span className={styles.badge}>1</span>
                <button type="button" className={styles.outbound} disabled={!tell.composeUrl} onClick={() => tell.composeUrl && void openWebAddress(tell.composeUrl)}>
                  Open {site}'s new message<Icon name="external" />
                </button>
                <span className={styles.hint}>at {site}</span>
              </li>
              <li>
                <span className={styles.badge}>2</span>
                <Button disabled={pending.length === 0} onClick={() => void copy("addresses", pending.map((p) => p.email).join(", "))}>
                  {copied === "addresses" ? "Copied" : "Copy the addresses"}
                </Button>
                <span className={styles.hint}>paste all {pending.length} into Bcc, so people do not see each other</span>
              </li>
              <li>
                <span className={styles.badge}>3</span>
                <Button onClick={() => void copy("subject", subjectNow)}>{copied === "subject" ? "Copied" : "Copy the subject"}</Button>
                <Button onClick={() => void copy("message", bodyNow)}>{copied === "message" ? "Copied" : "Copy the message"}</Button>
                <span className={styles.hint}>paste them, then send at {site}</span>
              </li>
              <li>
                <span className={styles.badge}>4</span>
                <Button variant="primary" disabled={busy || pending.length === 0} onClick={() => void run(() => unwrap(commands.gmailTellTold()))}>
                  I sent it to {pending.length} {pending.length === 1 ? "person" : "people"}
                </Button>
                <span className={styles.hint}>when it is sent</span>
              </li>
            </ol>
          ) : pending.length === 0 && picked.length > 0 && !tell.sending ? (
            <div className={styles.row}>
              <span className={styles.done}>
                Done. Sent to {picked.length} {picked.length === 1 ? "person" : "people"} from {from}. Pick more to tell
                them too.
              </span>
              <Button onClick={() => setShowResults(true)}>See who was sent</Button>
            </div>
          ) : (
            <div className={styles.row}>
              <Button variant="primary" disabled={busy || !tell.canSend || pending.length === 0} onClick={() => setConfirming(true)}>
                {tell.sending ? "Sending…" : `Send to ${pending.length} ${pending.length === 1 ? "person" : "people"}`}
              </Button>
            </div>
          )}
          <div className={styles.row}>
            <Button disabled={busy} onClick={() => void run(() => unwrap(commands.gmailTellFinishWithout()))}>
              Finish without telling anyone
            </Button>
            {tell.nobody && <span className={styles.done}>Done. You chose to tell nobody.</span>}
          </div>
          <ErrorLine text={error} className={styles.error} />
        </section>
      </div>
      {confirming && (
        <ConfirmSend tell={tell} count={pending.length} subject={subjectNow} busy={busy} onConfirm={send} onCancel={() => setConfirming(false)} />
      )}
    </div>
  );
}

function PersonRow({ person, busy, onToggle }: { person: TellPerson; busy: boolean; onToggle: () => void }) {
  const tag = person.outcome === "sent" ? "Sent" : person.outcome === "told" ? "Told" : person.outcome === "failed" ? "Failed" : null;
  return (
    <label className={person.email ? styles.person : `${styles.person} ${styles.off}`}>
      <input type="checkbox" checked={person.picked} disabled={busy || !person.email} onChange={onToggle} />
      <span className={styles.who}>
        <span className={styles.strong}>{person.name}</span>
        <span className={styles.hint}>{person.email ?? "No email address"}</span>
      </span>
      {tag && <span className={tag === "Failed" ? styles.hint : styles.done}>{tag}</span>}
    </label>
  );
}

function ConfirmSend({
  tell,
  count,
  subject,
  busy,
  onConfirm,
  onCancel,
}: {
  tell: Tell;
  count: number;
  subject: string;
  busy: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const names = tell.people.filter((p) => p.picked && p.outcome !== "sent" && p.outcome !== "told").map((p) => p.name);
  const people = count === 1 ? "1 person" : `${count} people`;
  return (
    <ConfirmDialog
      title={`Send to ${people}?`}
      confirmLabel={count === 1 ? "Send 1 message" : `Send ${count} messages`}
      cancelLabel="Back to the message"
      tone="primary"
      busy={busy}
      onConfirm={onConfirm}
      onCancel={onCancel}
    >
      <p>
        Each person gets their own message from {tell.newAddress}, with the subject "{subject}". A message cannot be taken
        back once it is sent.
      </p>
      <p className={styles.namesBox}>
        {names.slice(0, 4).join(", ")}
        {names.length > 4 ? `, and ${names.length - 4} more.` : "."}
      </p>
      <p className={styles.hint}>
        This app connects to {tell.server} to send, signed in for {tell.newAddress}. It connects to no other server for
        this.
      </p>
    </ConfirmDialog>
  );
}

function Results({
  tell,
  busy,
  confirming,
  onRetry,
  onBack,
  onConfirm,
  onCancel,
}: {
  tell: Tell;
  busy: boolean;
  confirming: boolean;
  onRetry: () => void;
  onBack: () => void;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const picked = tell.people.filter((p) => p.picked && p.email);
  const sent = picked.filter((p) => p.outcome === "sent" || p.outcome === "told");
  const failed = picked.filter((p) => p.outcome === "failed");
  const rows = [...failed, ...sent];
  return (
    <div>
      <ErrorLine text={tell.problem} className={styles.error} />
      <StepHelp stepId="accounts.tell-sent" title="About telling your contacts">
        Messages that were sent stay sent. Retry sends only to the people it failed for.
      </StepHelp>
      <section className={styles.results}>
        <div className={styles.listHead}>
          <span className={styles.resultsTitle}>
            {sent.length} of {picked.length} sent
          </span>
          {failed.length > 0 && <Pill tone="failed">{failed.length} failed</Pill>}
          <span className={styles.push}>
            {failed.length > 0 && (
              <Button variant="primary" disabled={busy} onClick={onRetry}>
                Retry the {failed.length}
              </Button>
            )}
          </span>
        </div>
        <p className={styles.hint}>Sent from {tell.newAddress}, one message each.</p>
        <div className={styles.tableWrap}>
          <table className={styles.table}>
            <thead>
              <tr>
                <th>Person</th>
                <th>Address</th>
                <th>Result</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((p) => (
                <tr key={p.email}>
                  <td className={styles.strong}>{p.name}</td>
                  <td>{p.email}</td>
                  <td>
                    {p.outcome === "failed" ? (
                      <span className={styles.refused}>
                        <span className={styles.mark} aria-hidden="true">
                          !
                        </span>
                        Failed. {p.message}
                      </span>
                    ) : (
                      <span className={styles.done}>{p.outcome === "told" ? "Told" : "Sent"}</span>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <div className={styles.row}>
          <Button onClick={onBack}>Tell more people</Button>
          <span className={styles.hint}>People already told show as sent.</span>
        </div>
      </section>
      {confirming && (
        <ConfirmSend tell={tell} count={failed.length} subject={tell.subject} busy={busy} onConfirm={onConfirm} onCancel={onCancel} />
      )}
    </div>
  );
}
