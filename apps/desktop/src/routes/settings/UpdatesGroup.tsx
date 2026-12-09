import { useCallback, useEffect, useState } from "react";

import { commands, errorText, longDate, unwrap, useAction, type ReadyUpdate, type UpdateState } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ConsequenceList, ErrorLine, FormRow, GroupBox, Icon, ReleaseNotes, Switch } from "@freeorbit/ui-kit";

import text from "../../parts/DialogText.module.css";
import { TryAgainRow } from "./TryAgainRow.tsx";
import styles from "./Settings.module.css";

/** What the Version row says under the number. */
function checkedNote(state: UpdateState, newest: boolean): string {
  if (!state.available) return "This build cannot update itself yet.";
  if (newest) return "This is the newest version.";
  if (state.lastChecked == null) return "Not checked yet.";
  const when = longDate(state.lastChecked);
  return when === longDate(Date.now() / 1000) ? "Checked today." : `Checked ${when}.`;
}

/** The update check's row, shared with the first-run setup (APP-20, APP-46.4): off until allowed. */
export function UpdateCheckRow({
  label = "Check at launch",
  checked,
  available,
  busy,
  onChange,
}: {
  label?: string;
  checked: boolean;
  available: boolean;
  busy: boolean;
  onChange: (allowed: boolean) => void;
}) {
  return (
    <FormRow label={label} note="Asks the update server when the app opens. It sees your internet address, and nothing else is sent.">
      <Switch label={label} checked={checked} disabled={busy || !available} showState onChange={onChange} />
    </FormRow>
  );
}

// The Updates group on app-settings and app-settings-update. APP-20: the check
// is off until the user allows it, and Check now is always the user's own ask.
export function UpdatesGroup() {
  const [state, setState] = useState<UpdateState | null>(null);
  const { busy, error, setError, run: act } = useAction();
  const [newest, setNewest] = useState(false);
  const [installing, setInstalling] = useState<ReadyUpdate | null>(null);

  const load = useCallback(() => {
    unwrap(commands.updateState())
      .then(setState)
      .catch((err: unknown) => setError(errorText(err)));
  }, [setError]);

  useEffect(load, [load]);

  async function run(action: () => Promise<unknown>) {
    await act(action);
    load();
  }

  const check = () =>
    void run(async () => {
      setNewest((await unwrap(commands.checkForUpdate())) === null);
    });

  // A read that failed says why, with Try again, as Support does (UI-055).
  if (!state) {
    return error ? (
      <GroupBox title="Updates" icon="update">
        <ErrorLine text={error} />
        <TryAgainRow onRetry={load} />
      </GroupBox>
    ) : null;
  }
  const ready = state.ready;
  return (
    <GroupBox title="Updates" icon="update">
      <FormRow label="Version" note={checkedNote(state, newest)}>
        <div className={styles.buttons}>
          <span>{state.version}</span>
          <Button size="small" disabled={busy || !state.available} onClick={check}>
            {busy ? "Checking…" : "Check now"}
          </Button>
        </div>
      </FormRow>
      {ready && (
        // CH-91: the notes as the changelog writes them, scrolling when long.
        <FormRow label="Update" stack>
          <div className={styles.buttons}>
            <span>Version {ready.version} is ready</span>
            <Button size="small" variant="primary" onClick={() => setInstalling(ready)}>
              <Icon name="download" />
              Install
            </Button>
          </div>
          {ready.notes && <ReleaseNotes notes={ready.notes} label={`What version ${ready.version} changes`} />}
        </FormRow>
      )}
      <UpdateCheckRow
        checked={state.checkAtLaunch}
        available={state.available}
        busy={busy}
        onChange={(allowed) => void run(() => unwrap(commands.setUpdateCheck(allowed)))}
      />
      <ErrorLine text={error} />
      {installing && <InstallDialog update={installing} onCancel={() => setInstalling(null)} />}
    </GroupBox>
  );
}

// app-confirm-update. APP-20: the app says what pauses before it pauses it. The
// names come from the job list, so this holds for any plugin.
function InstallDialog({ update, onCancel }: { update: ReadyUpdate; onCancel: () => void }) {
  const [running, setRunning] = useState<string[]>([]);
  // When the job list cannot be read, the dialog cannot say nothing is running (ERR-108).
  const [unknown, setUnknown] = useState(false);
  const { busy, error, run } = useAction();

  useEffect(() => {
    void unwrap(commands.listJobs())
      .then((jobs) => setRunning(jobs.filter((job) => job.state === "running").map((job) => job.title)))
      .catch(() => setUnknown(true));
  }, []);

  const label = running.length > 0 ? "Pause and install" : "Install";
  return (
    <ConfirmDialog
      title={`Install version ${update.version}?`}
      tone="primary"
      busy={busy}
      cancelLabel="Not now"
      confirmLabel={busy ? "Installing…" : label}
      onConfirm={() => void run(() => unwrap(commands.installUpdate()))}
      onCancel={onCancel}
    >
      <p className={text.lead}>Your progress and settings are kept.</p>
      <ConsequenceList tone="plain" label="What happens">
        {running.length > 0 && (
          <li>Anything running pauses at a safe point, and offers to resume afterward. Running now: {running.join(", ")}.</li>
        )}
        {unknown && <li>Anything running pauses at a safe point, and offers to resume afterward.</li>}
        <li>The update is checked against our signature.</li>
        <li>The app restarts.</li>
        <li>A plugin that asks for something new stays off until you accept it.</li>
      </ConsequenceList>
      <ErrorLine text={error} className={text.error} />
    </ConfirmDialog>
  );
}
