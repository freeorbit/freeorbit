import { useEffect, useState } from "react";

import { commands, longDate, type Restored, pickedName, pickFile, pickSaveTarget, unwrap, useAction } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ErrorLine, FormRow, Icon, insetClass, NoWrap, TextField } from "@freeorbit/ui-kit";

import styles from "./DataDialogs.module.css";
import { entriesDiffer, reconnectLines } from "./passphrase.ts";
import text from "./DialogText.module.css";

const BACKUP_FILTER = [{ name: "Freeorbit backup", extensions: ["age"] }];

function PassphraseRow({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <FormRow label={label}>
      <TextField
        className={styles.input}
        type="password"
        aria-label={label}
        autoComplete="off"
        spellCheck={false}
        value={value}
        onChange={(event) => onChange(event.target.value)}
      />
    </FormRow>
  );
}

// app-backup. APP-21: the passphrase is typed twice, since the app does not keep it.
export function BackupDialog({ onDone, onCancel }: { onDone: () => void; onCancel: () => void }) {
  const [passphrase, setPassphrase] = useState("");
  const [again, setAgain] = useState("");
  const { busy, error, setError, run } = useAction();

  async function chooseAndSave() {
    const problem = entriesDiffer(passphrase, again);
    if (problem) return setError(problem);
    if (!(await run(() => unwrap(commands.checkPassphrase(passphrase))))) return;
    const path = await pickSaveTarget({
      title: "Save the backup",
      defaultPath: "freeorbit-backup.age",
      filters: BACKUP_FILTER,
    });
    if (!path) return;
    await run(async () => {
      await unwrap(commands.backUp(path, passphrase));
      onDone();
    });
  }

  return (
    <ConfirmDialog
      title="Back up your data"
      tone="primary"
      busy={busy}
      confirmLabel={
        <>
          <Icon name="archive" />
          {busy ? "Saving the backup…" : "Choose where to save"}
        </>
      }
      onConfirm={() => void chooseAndSave()}
      onCancel={onCancel}
    >
      <p className={text.lead}>
        Choose a passphrase of at least 12 characters. It locks the backup file, and you need it to restore.
      </p>
      <div className={styles.fields}>
        <PassphraseRow label="Passphrase" value={passphrase} onChange={setPassphrase} />
        <PassphraseRow label="Again" value={again} onChange={setAgain} />
      </div>
      <p className={text.keptLabel}>In the backup</p>
      <ul className={insetClass(false, text.consequence)}>
        <li>Your settings</li>
        <li>What your plugins saved, and where your move stands</li>
      </ul>
      <p className={text.plainLabel}>Not in the backup</p>
      <ul className={insetClass(false, text.consequence)}>
        <li>Your passwords and API keys. After a restore, the app lists each one to connect again.</li>
      </ul>
      <p className={styles.note}>The app does not keep this passphrase. If you lose it, nobody can open the backup.</p>
      <ErrorLine text={error} className={text.error} />
    </ConfirmDialog>
  );
}

// app-restore. `fresh` is first run, where there is nothing to replace.
export function RestoreDialog({ fresh = false, onCancel }: { fresh?: boolean; onCancel: () => void }) {
  const [path, setPath] = useState<string | null>(null);
  const [passphrase, setPassphrase] = useState("");
  const { busy, error, setError, run } = useAction();

  async function choose() {
    const picked = await pickFile({ title: "Choose a backup", filters: BACKUP_FILTER });
    if (picked) setPath(picked);
  }

  async function restore() {
    if (!path) return setError("Choose the backup file.");
    if (!passphrase) return setError("Enter the passphrase for this backup.");
    await run(() => unwrap(commands.restoreBackup(path, passphrase)));
  }

  return (
    <ConfirmDialog
      title="Restore from a backup"
      tone={fresh ? "primary" : "danger"}
      busy={busy}
      confirmLabel={busy ? "Restoring…" : fresh ? "Restore" : "Replace and restore"}
      onConfirm={() => void restore()}
      onCancel={onCancel}
    >
      <p className={text.lead}>The app restarts when the restore is done.</p>
      <div className={styles.fields}>
        <FormRow label="Backup file">
          <div className={styles.fileRow}>
            <span className={styles.value}>{path ? pickedName(path) : "No file chosen"}</span>
            <Button onClick={() => void choose()} disabled={busy}>
              <Icon name="folder" />
              Choose
            </Button>
          </div>
        </FormRow>
        <PassphraseRow label="Passphrase" value={passphrase} onChange={setPassphrase} />
      </div>
      {!fresh && (
        <>
          <p className={text.removedLabel}>Replaced on this computer</p>
          <ul className={insetClass(false, text.consequence)}>
            <li>All your settings and everything your plugins saved</li>
            <li>Any work since this backup was made</li>
          </ul>
        </>
      )}
      <ErrorLine text={error} className={text.error} />
    </ConfirmDialog>
  );
}

// app-move-folder. APP-18: a failed copy leaves everything where it was.
// A folder that already holds Freeorbit data is offered to use instead, and
// nothing is copied over it (APP-18.7).
export function MoveFolderDialog({
  from,
  to,
  usedLabel,
  freeorbit,
  onCancel,
}: {
  from: string;
  to: string;
  usedLabel: string;
  freeorbit: boolean;
  onCancel: () => void;
}) {
  const { busy, error, run } = useAction();

  if (freeorbit) {
    return (
      <ConfirmDialog
        title="Use the Freeorbit data in that folder?"
        tone="primary"
        busy={busy}
        confirmLabel="Use this folder"
        onConfirm={() => void run(() => unwrap(commands.chooseDataFolder(to)))}
        onCancel={onCancel}
      >
        <p className={text.lead}>That folder already holds Freeorbit data. Nothing is copied over it.</p>
        <div className={styles.fields}>
          <FormRow label="Folder">
            <span className={styles.value}>{to}</span>
          </FormRow>
        </div>
        <p className={text.plainLabel}>What happens</p>
        <ul className={insetClass(false, text.consequence)}>
          <li>The app restarts on the data in that folder.</li>
          <li>Your data in {from} stays where it is, and is not shown.</li>
        </ul>
        <ErrorLine text={error} className={text.error} />
      </ConfirmDialog>
    );
  }

  return (
    <ConfirmDialog
      title="Move your data folder?"
      tone="primary"
      busy={busy}
      confirmLabel={busy ? "Moving…" : "Move"}
      onConfirm={() => void run(() => unwrap(commands.moveDataFolder(to)))}
      onCancel={onCancel}
    >
      <p className={text.lead}>Your progress and settings come with it.</p>
      <div className={styles.fields}>
        <FormRow label="From">
          <span className={styles.value}>{from}</span>
        </FormRow>
        <FormRow label="To">
          <span className={styles.value}>{to}</span>
        </FormRow>
      </div>
      <p className={text.plainLabel}>What happens</p>
      <ul className={insetClass(false, text.consequence)}>
        <li>Anything running pauses, and offers to resume afterward.</li>
        <li>{usedLabel} is copied and checked.</li>
        <li>The app restarts.</li>
        <li>The old folder is deleted. If the copy fails, nothing changes.</li>
      </ul>
      <ErrorLine text={error} className={text.error} />
    </ConfirmDialog>
  );
}

// app-restore-done. Shown once, the first time the shell opens after a restore.
export function RestoredNote() {
  const [restored, setRestored] = useState<Restored | null>(null);

  useEffect(() => {
    // Said once: a second call, as React's dev mode makes, gets null and keeps the first.
    void unwrap(commands.takeRestored()).then((found) => {
      if (found !== null) setRestored(found);
    });
  }, []);

  if (restored === null) return null;
  const close = () => setRestored(null);
  return (
    <ConfirmDialog title="Your data is back" tone="primary" confirmLabel="Continue" cancelLabel={null} onConfirm={close} onCancel={close}>
      <p className={text.lead}>Your settings and your progress are as they were on <NoWrap>{longDate(restored.made)}</NoWrap>.</p>
      <p className={text.plainLabel}>Still to do</p>
      <ul className={insetClass(false, text.consequence)}>
        {reconnectLines(restored).map((line) => (
          <li key={line}>{line}</li>
        ))}
        <li>Pick your files again if they are not where they were.</li>
      </ul>
    </ConfirmDialog>
  );
}
