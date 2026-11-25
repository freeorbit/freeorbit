import { useState, type ReactNode } from "react";

import { openWebAddress, type Finish, type RetireChoice } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, counted, Icon, Inset, OptionCard, Pill } from "@freeorbit/ui-kit";

import { StepHelp } from "../../parts/StepHelp.tsx";
import { dayLabel } from "../../text/format.ts";
import styles from "./Finish.module.css";

// gm-finish, gm-finish-retire-waiting, gm-confirm-retire, and gm-finish-done
// (GM-23). The plugin never deletes anything: the user does that on Google's page.
export function FinishRetire({
  finish,
  busy,
  onRetire,
  onOpenBackup,
  onOpenAccounts,
}: {
  finish: Finish;
  busy: boolean;
  onRetire: (choice: RetireChoice) => Promise<boolean>;
  onOpenBackup: () => void;
  onOpenAccounts: () => void;
}) {
  const [choice, setChoice] = useState<RetireChoice>("dormant");
  const [confirm, setConfirm] = useState(false);
  const waiting = finish.backup === "not-started";
  const gmail = finish.gmail ?? "your Gmail address";
  const newAddress = finish.watch.newAddress ?? "your new address";
  const provider = finish.watch.providerName ?? "your new provider";
  const toDo = (
    <Inset className={styles.inset}>
      <span>
        {finish.toDo === 0 ? "No services are left to do in Accounts." : `${counted(finish.toDo, "service is", "services are")} still to do in Accounts.`}
        {finish.retired === "deleted" && finish.toDo > 0 ? ` Mail sent to ${gmail} no longer reaches you once it is deleted.` : ""}
      </span>
      <Button variant="text" size="small" onClick={onOpenAccounts}>
        Go to Accounts
      </Button>
    </Inset>
  );

  return (
    <section className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Retire Gmail</h2>
        {finish.retired && <Pill tone="done">Done</Pill>}
      </div>
      <StepHelp stepId="finish.retire" title="About retiring Gmail">
        Either choice finishes the move. Keeping Gmail dormant leaves forwarding on. To delete, you confirm here, then
        delete on Google's own page.
      </StepHelp>

      {finish.retired ? (
        <Retired finish={finish} gmail={gmail} newAddress={newAddress} toDo={toDo} />
      ) : (
        <RetireOptions
          choice={choice}
          waiting={waiting}
          busy={busy}
          gmail={gmail}
          newAddress={newAddress}
          provider={provider}
          toDo={toDo}
          onOpenBackup={onOpenBackup}
          onPick={setChoice}
          onFinish={() => (choice === "dormant" ? void onRetire("dormant") : setConfirm(true))}
        />
      )}

      {confirm && (
        <RetireDialog
          finish={finish}
          gmail={gmail}
          newAddress={newAddress}
          busy={busy}
          onCancel={() => {
            setConfirm(false);
            setChoice("dormant");
          }}
          onConfirm={() => {
            setConfirm(false);
            void onRetire("deleted").then((ok) => {
              if (ok) void openWebAddress(finish.deletePage);
            });
          }}
        />
      )}
    </section>
  );
}

/** The finished move: which choice was made and when, what is still to do, and Google's delete page after a delete. */
function Retired({ finish, gmail, newAddress, toDo }: { finish: Finish; gmail: string; newAddress: string; toDo: ReactNode }) {
  return (
    <>
      <p className={styles.done}>The move is finished.</p>
      <p className={styles.secondary}>
        {finish.retired === "deleted"
          ? `You chose to delete ${gmail}. Deletion was started on Google's page${finish.retiredOn ? ` on ${dayLabel(finish.retiredOn)}` : ""}. This app cannot see whether Google finished it.`
          : `You kept ${gmail} dormant${finish.retiredOn ? ` on ${dayLabel(finish.retiredOn)}` : ""}. Forwarding stays on, so late mail still reaches ${newAddress}.`}
      </p>
      {toDo}
      <div className={styles.foot}>
        {finish.retired === "deleted" && (
          <Button size="small" onClick={() => void openWebAddress(finish.deletePage)}>
            Open Google's delete page
            <Icon name="external" />
          </Button>
        )}
        {finish.watch.mode === "mailbox" && !finish.watch.stopped && (
          <span className={styles.footNote}>Watching for missed services goes on until you stop it on the Watch step.</span>
        )}
      </div>
    </>
  );
}

/** The choice before the move is finished: what waits on the backup, the two retire cards, and the button that finishes. */
function RetireOptions({
  choice,
  waiting,
  busy,
  gmail,
  newAddress,
  provider,
  toDo,
  onOpenBackup,
  onPick,
  onFinish,
}: {
  choice: RetireChoice;
  waiting: boolean;
  busy: boolean;
  gmail: string;
  newAddress: string;
  provider: string;
  toDo: ReactNode;
  onOpenBackup: () => void;
  onPick: (choice: RetireChoice) => void;
  onFinish: () => void;
}) {
  return (
    <>
      {waiting ? (
        <Inset className={styles.inset}>
          <span>Retire waits for the final Takeout backup. Take it, or skip it on purpose.</span>
          <Button variant="text" size="small" onClick={onOpenBackup}>
            Go to the backup
          </Button>
        </Inset>
      ) : (
        <p className={styles.faint}>Choose what happens to {gmail}.</p>
      )}
      {toDo}
      <div className={styles.options} role="radiogroup" aria-label="What happens to Gmail">
        <Option
          checked={!waiting && choice === "dormant"}
          disabled={waiting}
          title="Keep Gmail dormant"
          body={`Gmail stays open with forwarding on, so late mail still reaches ${newAddress}. You can delete it later.`}
          onPick={() => onPick("dormant")}
        />
        <Option
          checked={!waiting && choice === "deleted"}
          disabled={waiting}
          title="Delete the mailbox"
          body={`You delete Gmail on Google's own page. Mail copied to ${provider} stays. The rest of the Google account is not removed.`}
          onPick={() => onPick("deleted")}
        />
      </div>
      <div className={styles.foot}>
        <Button variant="primary" disabled={waiting || busy} onClick={onFinish}>
          {waiting ? "Finish" : choice === "dormant" ? "Keep dormant and finish" : "Delete the mailbox…"}
        </Button>
        <span className={styles.footNote}>
          {waiting ? "Choose after the backup step." : choice === "dormant" ? "Forwarding and watching stay on." : "You confirm first."}
        </span>
      </div>
    </>
  );
}

/** The confirmation before Google's delete page: what is lost, what stays in the Google account, and what is kept (gm-confirm-retire). */
function RetireDialog({
  finish,
  gmail,
  newAddress,
  busy,
  onCancel,
  onConfirm,
}: {
  finish: Finish;
  gmail: string;
  newAddress: string;
  busy: boolean;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  return (
    <ConfirmDialog
      title="Delete the Gmail mailbox?"
      confirmLabel="Continue to Google"
      cancelLabel="Keep Gmail dormant"
      busy={busy}
      onCancel={onCancel}
      onConfirm={onConfirm}
    >
      <p>
        Google deletes {gmail} and all of its mail. Google may not let you undo it. You finish this on Google's own
        page.
      </p>
      {/* GM-23.10: forwarding and Move only when they hold; the sign-in always. */}
      <p className={styles.dangerLabel}>Before you delete</p>
      <Inset className={styles.dialogList}>
        {finish.forwardingOn && <span>Forwarding is still on. Once Gmail is gone, mail sent to it no longer reaches you.</span>}
        {!finish.moveChecked && <span>The copy in Move is not checked yet.</span>}
        <span>
          Google asks for a sign-in address that is not Gmail and checks it first. It can be {newAddress}.
        </span>
      </Inset>
      <p className={styles.dangerLabel}>Still in your Google account. This plugin does not remove it.</p>
      <Inset className={styles.dialogList}>
        <span>Drive and Photos</span>
        <span>Purchases and subscriptions on Google Play</span>
        <span>Sign-in on your Android phone</span>
      </Inset>
      <p className={styles.keptLabel}>Kept</p>
      <Inset className={styles.dialogList}>
        <span>Mail copied to {newAddress}</span>
        {finish.backup === "done" && finish.backupOn && <span>Your Takeout backup from {dayLabel(finish.backupOn)}</span>}
        <span>Your checklist in Freeorbit</span>
      </Inset>
    </ConfirmDialog>
  );
}

// One retire choice, as a bordered radio card.
function Option({
  checked,
  disabled,
  title,
  body,
  onPick,
}: {
  checked: boolean;
  disabled: boolean;
  title: string;
  body: string;
  onPick: () => void;
}) {
  return (
    <OptionCard name="retire" value={title} checked={checked} disabled={disabled} title={title} onPick={onPick}>
      <span className={styles.optionBody}>{body}</span>
    </OptionCard>
  );
}
