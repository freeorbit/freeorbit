import { useState } from "react";

import {
  commands,
  openWebAddress,
  unwrap,
  type Forward,
  type ForwardStep,
  type Mark,
  type MoveView,
  type Review,
  type ReviewRow,
} from "@freeorbit/plugin-client";
import { Button, Icon, OptionCard, Panel, Pill, Rows, Segmented, StepNumber, Tooltip } from "@freeorbit/ui-kit";

import { StepHelp } from "../../parts/StepHelp.tsx";
import styles from "./MoveSteps.module.css";

const GMAIL_FORWARDING = "https://mail.google.com/mail/u/0/#settings/fwdandpop";
const GMAIL_FILTERS = "https://mail.google.com/mail/u/0/#settings/filters";

type Run = (action: () => Promise<MoveView>) => Promise<void>;

// gm-move-forward, gm-move-forward-on (GM-11). The user does each step in
// Gmail. This app only records what they say they did.
export function ForwardMail({
  forward,
  address,
  site,
  busy,
  run,
}: {
  forward: Forward;
  address: string;
  site: string;
  busy: boolean;
  run: Run;
}) {
  const [keep, setKeep] = useState(forward.keepCopy);
  const [turningOff, setTurningOff] = useState(false);
  const step = (next: ForwardStep) => void run(() => unwrap(commands.uplinkForwardStep(next)));
  const pill = forward.turnedOn ? "On in Gmail" : forward.added ? "Waiting on you" : "Not started";

  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Forward new mail</h2>
        <Pill tone={forward.turnedOn ? "done" : forward.added ? "waiting" : "none"}>{pill}</Pill>
        {forward.turnedOn && (
          <span className={styles.headAction}>
            <Button size="small" onClick={() => setTurningOff(!turningOff)}>Steps to turn it off</Button>
          </span>
        )}
      </div>
      <StepHelp stepId="move.forward" title="About forwarding new mail">
        {`You turn forwarding on in Gmail yourself. This app does not change Gmail. Google sends a confirmation to ${address} first, and forwarding starts once you confirm it.`}
      </StepHelp>
      {turningOff && (
        <Panel inner className={styles.approve}>
          <div className={styles.strong}>Turning forwarding off in Gmail</div>
          <p className={styles.quiet}>
            In Gmail's forwarding settings, pick "Disable forwarding" and save. This app does not change Gmail, so come
            back and say when it is off.
          </p>
          <div className={styles.row}>
            <OpenGmail label="Open Gmail's forwarding settings" url={GMAIL_FORWARDING} />
            <Button variant="primary" disabled={busy} onClick={() => step("off")}>
              I turned it off
            </Button>
          </div>
        </Panel>
      )}
      <ol className={styles.steps}>
        <li className={styles.step}>
          <StepNumber>1</StepNumber>
          <div className={styles.body}>
            {/* Once the address is confirmed, the done steps shrink to one line, as gm-move-forward-on draws it (D-GM-118). */}
            <p className={styles.line}>
              {forward.confirmed
                ? `Add ${address} as a forwarding address in Gmail.`
                : `In Gmail, open Settings, then Forwarding and POP/IMAP, and add ${address} as a forwarding address.`}
            </p>
            {forward.added ? (
              <>
                {/* The button stays after step 1, as gm-move-forward draws it, so the settings are one click away. */}
                {!forward.confirmed && (
                  <div className={styles.row}>
                    <OpenGmail label="Open Gmail's forwarding settings" url={GMAIL_FORWARDING} />
                  </div>
                )}
                <p className={styles.done}>Done. You said you added it.</p>
              </>
            ) : (
              <div className={styles.row}>
                <OpenGmail label="Open Gmail's forwarding settings" url={GMAIL_FORWARDING} />
                <Button variant="primary" disabled={busy} onClick={() => step("added")}>
                  I added it
                </Button>
              </div>
            )}
          </div>
        </li>
        <li className={styles.step}>
          <StepNumber>2</StepNumber>
          <div className={styles.body}>
            <p className={forward.added ? styles.line : `${styles.line} ${styles.waiting}`}>
              {forward.confirmed
                ? `Confirm Google's mail in ${site}.`
                : `Google sends a confirmation to ${address}. Open it in ${site} and follow its link.`}
            </p>
            {forward.confirmed ? (
              <p className={styles.done}>Done.</p>
            ) : (
              forward.added && (
                <>
                  <p className={styles.quiet}>It can take a few minutes. Look in Spam if it does not show.</p>
                  <div className={styles.row}>
                    <Button size="small" variant="primary" disabled={busy} onClick={() => step("confirmed")}>
                      I confirmed it
                    </Button>
                  </div>
                </>
              )
            )}
          </div>
        </li>
        <li className={styles.step}>
          <StepNumber>3</StepNumber>
          <div className={styles.body}>
            <p className={forward.confirmed ? styles.line : `${styles.line} ${styles.waiting}`}>
              {forward.confirmed
                ? 'In Gmail, turn on "Forward a copy of incoming mail" and pick what Gmail does with its copy.'
                : "Turn forwarding on, and choose what Gmail does with its copy."}
            </p>
            {forward.confirmed && (
              <>
                <div className={styles.row}>
                  <OpenGmail label="Open Gmail's forwarding settings" url={GMAIL_FORWARDING} />
                </div>
                <KeepCopy forward={forward} keep={keep} busy={busy} onKeep={setKeep} onStep={step} />
                {forward.turnedOn && (
                  <p className={styles.done}>
                    You said forwarding is on in Gmail,{" "}
                    {forward.keepCopy ? "keeping a copy there." : "with Gmail's copy deleted."}
                  </p>
                )}
              </>
            )}
          </div>
        </li>
      </ol>
      {forward.turnedOn && (
        <div className={styles.after}>
          <div className={styles.afterLabel}>While forwarding is on</div>
          <p>New Gmail reaches {address}, and Finish uses it to spot services you missed.</p>
        </div>
      )}
    </div>
  );
}

/** Step 3's question: what the user chose in Gmail for its copy. The app only remembers it. */
function KeepCopy({
  forward,
  keep,
  busy,
  onKeep,
  onStep,
}: {
  forward: Forward;
  keep: boolean;
  busy: boolean;
  onKeep: (keep: boolean) => void;
  onStep: (next: ForwardStep) => void;
}) {
  return (
    <Panel inner className={styles.approve}>
      <div className={styles.strong}>Which did you pick in Gmail?</div>
      <p className={styles.quiet}>
        This app does not change Gmail. It only remembers what you set there, so the next steps know.
      </p>
      <div className={styles.options} role="radiogroup" aria-label="What Gmail does with its copy">
        {[
          { value: true, title: "I kept a copy in Gmail", hint: "Gmail's option \"keep Gmail's copy in the Inbox\"." },
          {
            value: false,
            title: "I chose not to keep a copy",
            hint: "Gmail's option \"delete Gmail's copy\". It goes to Gmail's Trash.",
          },
        ].map((option) => {
          const picked = forward.turnedOn ? forward.keepCopy === option.value : keep === option.value;
          return (
            <OptionCard
              key={String(option.value)}
              name="keep-copy"
              value={String(option.value)}
              checked={picked}
              disabled={busy}
              title={option.title}
              onPick={() => {
                onKeep(option.value);
                if (forward.turnedOn) onStep(option.value ? "on-keeping-copy" : "on-not-keeping");
              }}
            >
              <span className={styles.hint}>{option.hint}</span>
            </OptionCard>
          );
        })}
      </div>
      {!forward.turnedOn && (
        <div className={styles.row}>
          <Button
            variant="primary"
            disabled={busy}
            onClick={() => onStep(keep ? "on-keeping-copy" : "on-not-keeping")}
          >
            Forwarding is on in Gmail
          </Button>
        </div>
      )}
    </Panel>
  );
}

function OpenGmail({ label, url }: { label: string; url: string }) {
  return (
    <Tooltip text={url}>
      <Button size="small" onClick={() => void openWebAddress(url)}>
        {label}
        <Icon name="external" size="small" />
      </Button>
    </Tooltip>
  );
}

// gm-move-filters, gm-move-filters-none (GM-12). Nothing is recreated. The
// user marks each row, and the marks are kept.
export function FiltersAndLabels({
  review,
  site,
  fromGmail,
  busy,
  run,
}: {
  review: Review;
  site: string;
  /** Mail came over IMAP, which carries no filters (GM-12.6). */
  fromGmail: boolean;
  busy: boolean;
  run: Run;
}) {
  const marked = [...review.filters, ...review.labels].some((row) => row.mark);
  const mark = (kind: "filter" | "label", row: ReviewRow, next: Mark) =>
    void run(() => unwrap(commands.uplinkReviewMark(kind, row.key, row.mark === next ? null : next)));
  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Filters and labels</h2>
        <Pill tone={marked ? "progress" : "none"}>{marked ? "In progress" : "Not started"}</Pill>
      </div>
      <StepHelp stepId="move.filters" title="About filters and labels">
        {`Nothing is recreated for you. Mark each one “Recreate myself” to set it up at ${site} later, or “Ignore” to leave it behind. The marks are kept.`}
      </StepHelp>
      {review.filterFile ? (
        <MarkList
          label="Filters"
          rows={review.filters}
          first={4}
          busy={busy}
          empty="The archive's filter file has no filters."
          onMark={(row, next) => mark("filter", row, next)}
        />
      ) : (
        <Panel inner className={styles.approve}>
          <div className={styles.strong}>
            {fromGmail ? "Filters come with a Takeout archive" : "This archive has no filters file"}
          </div>
          <p className={styles.quiet}>
            {fromGmail
              ? "Gmail over IMAP gives mail only. Bring in a Takeout archive on Prepare to list them here, or read them in Gmail: Settings, then Filters and Blocked Addresses. Labels are below, from your mail."
              : "Read them in Gmail instead: Settings, then Filters and Blocked Addresses. Labels are below, from your mail."}
          </p>
          <div className={styles.row}>
            <OpenGmail label="Open Gmail's filter settings" url={GMAIL_FILTERS} />
          </div>
        </Panel>
      )}
      <MarkList
        label="Labels"
        rows={review.labels}
        first={3}
        busy={busy}
        empty="Your mail has no labels of your own."
        onMark={(row, next) => mark("label", row, next)}
      />
    </div>
  );
}

function MarkList({
  label,
  rows,
  first,
  busy,
  empty,
  onMark,
}: {
  label: string;
  rows: ReviewRow[];
  first: number;
  busy: boolean;
  empty: string;
  onMark: (row: ReviewRow, next: Mark) => void;
}) {
  const [all, setAll] = useState(false);
  const shown = all ? rows : rows.slice(0, first);
  const marked = rows.filter((row) => row.mark).length;
  return (
    <>
      <div className={styles.listHead}>
        <span className={styles.label}>{label}</span>
        <span className={styles.quiet}>
          {rows.length} · {marked} marked
        </span>
      </div>
      {rows.length === 0 ? (
        <p className={styles.quiet}>{empty}</p>
      ) : (
        <Rows className={styles.markRows}>
          {shown.map((row) => (
            <div key={row.key} className={styles.markRow}>
              <span>
                <span className={styles.strong}>{row.title}</span>
                {label === "Labels" ? (
                  <span className={styles.hint}> · {row.detail}</span>
                ) : (
                  <>
                    <br />
                    <span className={styles.hint}>{row.detail}</span>
                  </>
                )}
              </span>
              <Segmented
                label={`Mark ${row.title}`}
                options={[
                  { value: "recreate", label: "Recreate myself" },
                  { value: "ignore", label: "Ignore" },
                ]}
                value={row.mark === "recreate" || row.mark === "ignore" ? row.mark : null}
                disabled={busy}
                onChange={(value) => onMark(row, value)}
              />
            </div>
          ))}
          {rows.length > first && (
            <div className={styles.markRow}>
              <span className={styles.hint}>{all ? "" : `${rows.length - first} more`}</span>
              <Button variant="text" size="small" inline onClick={() => setAll(!all)}>
                {all ? "Show fewer" : "Show all"}
              </Button>
            </div>
          )}
        </Rows>
      )}
    </>
  );
}
