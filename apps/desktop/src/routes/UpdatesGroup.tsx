import { useCallback, useEffect, useState } from "react";

import { commands, errorText, unwrap, type ReadyUpdate, type UpdateState } from "@dealphabet/plugin-client";
import { Button, ConfirmDialog, FormRow, GroupBox, Icon, Switch } from "@dealphabet/ui-kit";

import { backupDate } from "./DataDialogs.tsx";
import dialogStyles from "./DataDialogs.module.css";
import styles from "./Settings.module.css";

/** What the Version row says under the number. */
function checkedNote(state: UpdateState, newest: boolean): string {
  if (!state.available) return "This build cannot update itself yet.";
  if (newest) return "This is the newest version.";
  if (state.lastChecked == null) return "Not checked yet.";
  const when = backupDate(state.lastChecked);
  return when === backupDate(Date.now() / 1000) ? "Checked today." : `Checked ${when}.`;
}

// The Updates group on app-settings and app-settings-update. APP-20: the check
// is off until the user allows it, and Check now is always the user's own ask.
export function UpdatesGroup() {
  const [state, setState] = useState<UpdateState | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [newest, setNewest] = useState(false);
  const [installing, setInstalling] = useState<ReadyUpdate | null>(null);

  const load = useCallback(() => {
    unwrap(commands.updateState())
      .then(setState)
      .catch((err: unknown) => setError(errorText(err)));
  }, []);

  useEffect(load, [load]);

  async function run(action: () => Promise<unknown>) {
    setBusy(true);
    setError(null);
    try {
      await action();
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
      load();
    }
  }

  const check = () =>
    void run(async () => {
      setNewest((await unwrap(commands.checkForUpdate())) === null);
    });

  if (!state) {
    return error ? (
      <GroupBox title="Updates" icon="update">
        <p role="alert" className={styles.error}>
          {error}
        </p>
      </GroupBox>
    ) : null;
  }
  const ready = state.ready;
  return (
    <GroupBox title="Updates" icon="update">
      <FormRow label="Version" note={checkedNote(state, newest)}>
        <div className={styles.buttons}>
          <span>{state.version}</span>
          <Button disabled={busy || !state.available} onClick={check}>
            {busy ? "Checking…" : "Check now"}
          </Button>
        </div>
      </FormRow>
      {ready && (
        <FormRow label="Update" note={ready.notes ?? undefined}>
          <div className={styles.buttons}>
            <span>Version {ready.version} is ready</span>
            <Button variant="primary" onClick={() => setInstalling(ready)}>
              <Icon name="download" />
              Install
            </Button>
          </div>
        </FormRow>
      )}
      <FormRow
        label="Check at launch"
        note="Asks the update server when the app opens. It sees your internet address, and nothing else is sent."
      >
        <div className={styles.buttons}>
          <Switch
            label="Check at launch"
            checked={state.checkAtLaunch}
            disabled={busy || !state.available}
            onChange={(allowed) => void run(() => unwrap(commands.setUpdateCheck(allowed)))}
          />
          <span>{state.checkAtLaunch ? "On" : "Off"}</span>
        </div>
      </FormRow>
      {error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}
      {installing && <InstallDialog update={installing} onCancel={() => setInstalling(null)} />}
    </GroupBox>
  );
}

// app-confirm-update. APP-20: the app says what pauses before it pauses it. The
// names come from the job list, so this holds for any plugin.
function InstallDialog({ update, onCancel }: { update: ReadyUpdate; onCancel: () => void }) {
  const [running, setRunning] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    void unwrap(commands.listJobs()).then((jobs) =>
      setRunning(jobs.filter((job) => job.state === "running" || job.state === "queued").map((job) => job.title)),
    );
  }, []);

  async function install() {
    setBusy(true);
    setError(null);
    try {
      await unwrap(commands.installUpdate());
    } catch (err) {
      setError(errorText(err));
      setBusy(false);
    }
  }

  const label = running.length > 0 ? "Pause and install" : "Install";
  return (
    <ConfirmDialog
      title={`Install version ${update.version}?`}
      tone="primary"
      busy={busy}
      cancelLabel="Not now"
      confirmLabel={busy ? "Installing…" : label}
      onConfirm={() => void install()}
      onCancel={onCancel}
    >
      <p className={dialogStyles.lead}>Your progress and settings are kept.</p>
      <p className={dialogStyles.plainLabel}>What happens</p>
      <ul className={dialogStyles.consequence}>
        {running.length > 0 && (
          <li>Anything running pauses at a safe point, and offers to resume afterward. Running now: {running.join(", ")}.</li>
        )}
        <li>The update is checked against our signature.</li>
        <li>The app restarts.</li>
        <li>A plugin that asks for something new stays off until you accept it.</li>
      </ul>
      {error && (
        <p role="alert" className={dialogStyles.error}>
          {error}
        </p>
      )}
    </ConfirmDialog>
  );
}
