import { useEffect, useState } from "react";

import { commands, errorText, pickFile, pickSaveTarget, unwrap } from "@dealphabet/plugin-client";
import { Button, ConfirmDialog, FormRow, Icon } from "@dealphabet/ui-kit";

import styles from "./DataDialogs.module.css";

const BACKUP_FILTER = [{ name: "Dealphabet backup", extensions: ["age"] }];

/** A date a backup was made, from Unix seconds. */
export function backupDate(seconds: number): string {
  return new Date(seconds * 1000).toLocaleDateString(undefined, {
    day: "numeric",
    month: "long",
    year: "numeric",
  });
}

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
      <input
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

function Problem({ text }: { text: string | null }) {
  if (!text) return null;
  return (
    <p role="alert" className={styles.error}>
      {text}
    </p>
  );
}

/** Run a dialog's one action, keeping its error in the dialog. */
function useAction() {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function run(action: () => Promise<unknown>) {
    setBusy(true);
    setError(null);
    try {
      await action();
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

  return { busy, error, setError, run };
}

// app-backup. APP-21: the passphrase is typed twice, since the app does not keep it.
export function BackupDialog({ onDone, onCancel }: { onDone: () => void; onCancel: () => void }) {
  const [passphrase, setPassphrase] = useState("");
  const [again, setAgain] = useState("");
  const { busy, error, setError, run } = useAction();

  async function chooseAndSave() {
    if (!passphrase) return setError("Choose a passphrase.");
    if (passphrase !== again) return setError("The two passphrases do not match.");
    const path = await pickSaveTarget({
      title: "Save the backup",
      defaultPath: "dealphabet-backup.age",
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
      <p className={styles.lead}>Choose a passphrase. It locks the backup file, and you need it to restore.</p>
      <div className={styles.fields}>
        <PassphraseRow label="Passphrase" value={passphrase} onChange={setPassphrase} />
        <PassphraseRow label="Again" value={again} onChange={setAgain} />
      </div>
      <p className={styles.keptLabel}>In the backup</p>
      <ul className={styles.consequence}>
        <li>Your settings</li>
        <li>What your plugins saved, and where your move stands</li>
      </ul>
      <p className={styles.plainLabel}>Not in the backup</p>
      <ul className={styles.consequence}>
        <li>Your passwords. You sign in again after a restore.</li>
      </ul>
      <p className={styles.note}>The app does not keep this passphrase. If you lose it, nobody can open the backup.</p>
      <Problem text={error} />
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
      <p className={styles.lead}>The app restarts when the restore is done.</p>
      <div className={styles.fields}>
        <FormRow label="Backup file">
          <div className={styles.fileRow}>
            <span className={styles.value}>{path ? fileName(path) : "No file chosen"}</span>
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
          <p className={styles.removedLabel}>Replaced on this computer</p>
          <ul className={styles.consequence}>
            <li>All your settings and everything your plugins saved</li>
            <li>Any work since this backup was made</li>
          </ul>
        </>
      )}
      <Problem text={error} />
    </ConfirmDialog>
  );
}

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

// app-move-folder. APP-18: a failed copy leaves everything where it was.
export function MoveFolderDialog({
  from,
  to,
  usedLabel,
  onCancel,
}: {
  from: string;
  to: string;
  usedLabel: string;
  onCancel: () => void;
}) {
  const { busy, error, run } = useAction();

  return (
    <ConfirmDialog
      title="Move your data folder?"
      tone="primary"
      busy={busy}
      confirmLabel={busy ? "Moving…" : "Move"}
      onConfirm={() => void run(() => unwrap(commands.moveDataFolder(to)))}
      onCancel={onCancel}
    >
      <p className={styles.lead}>Your progress and settings come with it.</p>
      <div className={styles.fields}>
        <FormRow label="From">
          <span className={styles.value}>{from}</span>
        </FormRow>
        <FormRow label="To">
          <span className={styles.value}>{to}</span>
        </FormRow>
      </div>
      <p className={styles.plainLabel}>What happens</p>
      <ul className={styles.consequence}>
        <li>Anything running pauses, and offers to resume afterward.</li>
        <li>{usedLabel} is copied and checked.</li>
        <li>The app restarts.</li>
        <li>The old folder is deleted. If the copy fails, nothing changes.</li>
      </ul>
      <Problem text={error} />
    </ConfirmDialog>
  );
}

// app-restore-done. Shown once, the first time the shell opens after a restore.
export function RestoredNote() {
  const [made, setMade] = useState<number | null>(null);

  useEffect(() => {
    void unwrap(commands.takeRestoredFrom()).then((seconds) => {
      if (seconds !== null) setMade(seconds);
    });
  }, []);

  if (made === null) return null;
  const close = () => setMade(null);
  return (
    <ConfirmDialog title="Your data is back" tone="primary" confirmLabel="Continue" cancelLabel={null} onConfirm={close} onCancel={close}>
      <p className={styles.lead}>Your settings and your progress are as they were on {backupDate(made)}.</p>
      <p className={styles.plainLabel}>Still to do</p>
      <ul className={styles.consequence}>
        <li>Sign in again. Passwords are not in a backup, so each plugin asks when it needs one.</li>
        <li>Pick your files again if they are not where they were.</li>
      </ul>
    </ConfirmDialog>
  );
}
