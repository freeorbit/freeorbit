import { useState } from "react";

import { openWebAddress, type Finish } from "@dealphabet/plugin-client";
import { Button, ConfirmDialog, Icon, Pill } from "@dealphabet/ui-kit";

import { TAKEOUT_PAGE } from "../../constants.ts";
import { StepHelp } from "../../StepHelp.tsx";
import { dayLabel } from "../../format.ts";
import styles from "./Finish.module.css";

const NOT_BACKED_UP = ["Drive and Photos", "YouTube, Keep, and Maps", "Purchases on Google Play"];

// gm-finish-backup and gm-confirm-skip-backup (GM-22). Skip needs the
// confirmation that the app's copy is not a full Google account archive.
export function FinishBackup({
  finish,
  busy,
  onSet,
}: {
  finish: Finish;
  busy: boolean;
  onSet: (state: Finish["backup"]) => void;
}) {
  const [confirm, setConfirm] = useState(false);
  const state = finish.backup;
  const pill = state === "done" ? "Done" : state === "skipped" ? "Skipped" : "Not started";
  const newAddress = finish.watch.newAddress;

  return (
    <section className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Final Takeout backup</h2>
        <Pill tone={state === "done" ? "done" : state === "skipped" ? "skipped" : "none"}>{pill}</Pill>
      </div>
      <StepHelp stepId="finish.backup" title="About the final backup">
        Takeout is Google's own copy of your account, with every product you tick. This app copied your mail, contacts,
        and calendar only. That is not a full archive of the Google account.
      </StepHelp>

      <ol className={styles.steps}>
        <li className={styles.step}>
          <span className={styles.badge} aria-hidden="true">1</span>
          <div>
            <p>Open Google Takeout and keep every product ticked.</p>
            <Button className={styles.small} onClick={() => void openWebAddress(TAKEOUT_PAGE)}>
              Open Google Takeout
                <Icon name="external" />
            </Button>
          </div>
        </li>
        <li className={styles.step}>
          <span className={styles.badge} aria-hidden="true">2</span>
          <p>Google mails a download link when the archive is ready. It can take hours or days.</p>
        </li>
        <li className={styles.step}>
          <span className={styles.badge} aria-hidden="true">3</span>
          <p>Download every part, and keep them somewhere safe that is not this computer.</p>
        </li>
      </ol>

      <p className={styles.label}>
        <span>Not backed up by this plugin</span>
      </p>
      <div className={styles.list}>
        {NOT_BACKED_UP.map((line) => (
          <span key={line}>{line}</span>
        ))}
      </div>

      <div className={styles.foot}>
        {state === "not-started" ? (
          <>
            <Button variant="primary" disabled={busy} onClick={() => onSet("done")}>
              Mark the backup done
            </Button>
            <Button disabled={busy} onClick={() => setConfirm(true)}>
              Skip the backup
            </Button>
          </>
        ) : (
          <>
            <span className={styles.footNote}>
              {state === "done" ? "Backup marked done" : "Backup skipped"}
              {finish.backupOn ? ` on ${dayLabel(finish.backupOn)}.` : "."}
            </span>
            {!finish.retired && (
              <Button className={styles.small} disabled={busy} onClick={() => onSet("not-started")}>
                Undo
              </Button>
            )}
          </>
        )}
      </div>

      {confirm && (
        <ConfirmDialog
          title="Skip the final backup?"
          confirmLabel="Skip it"
          cancelLabel="Back to the backup"
          busy={busy}
          onCancel={() => setConfirm(false)}
          onConfirm={() => {
            setConfirm(false);
            onSet("skipped");
          }}
        >
          <p>
            The mail, contacts, and calendar this app copied are not a full Google account archive. Without Takeout, the
            rest of the account is not saved anywhere.
          </p>
          <p className={styles.dangerLabel}>Not saved without Takeout</p>
          <div className={styles.dialogList}>
            {NOT_BACKED_UP.map((line) => (
              <span key={line}>{line}</span>
            ))}
          </div>
          <p className={styles.keptLabel}>Kept</p>
          <div className={styles.dialogList}>
            <span>{newAddress ? `Mail copied to ${newAddress}` : "Mail copied to your new mailbox"}</span>
            <span>The contacts and calendar files you saved</span>
          </div>
        </ConfirmDialog>
      )}
    </section>
  );
}
