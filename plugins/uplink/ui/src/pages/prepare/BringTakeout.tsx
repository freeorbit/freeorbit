import type { PrepareStatus } from "@freeorbit/plugin-client";
import { openWebAddress, percent } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ErrorLine, Icon } from "@freeorbit/ui-kit";

import { archiveLine, gapLine, missingArchiveLine, movedFile } from "../../text/format.ts";
import { TAKEOUT_PAGE } from "../../plugin.ts";
import { ChosenFiles, OfferLine, RefusedLine, chosenStyles } from "./ChosenFiles.tsx";
import styles from "./Prepare.module.css";
import { counted } from "@freeorbit/ui-kit/format";

/** What the Takeout box can do. */
export interface BringActions {
  onChoose: () => void;
  onAddOffered: () => void;
  onRemove: (entry: number) => void;
  onRead: () => void;
  onForget: () => void;
  onResume: () => void;
}

// gm-prepare-imap, gm-prepare-files and its siblings: choose the Takeout's
// files, see what each holds, and read them (GM-01, D-GM-149 to D-GM-155),
// inside the "From a Takeout archive" box of the first step (GM-26).
export function Bring({
  status,
  busy,
  pickError,
  actions,
}: {
  status: PrepareStatus | null;
  busy: boolean;
  /** Why the last pick was refused, shown beside the button. */
  pickError?: string | null;
  actions: BringActions;
}) {
  const phase = status?.phase ?? "none";
  const files = status?.files ?? [];
  if (!status || files.length === 0) {
    return (
      <div>
        <p className={styles.intro}>
          Download your mail, contacts, and calendars from Google Takeout, then pick the file here. A snapshot of the
          day you export.
        </p>
        <div className={styles.useRow}>
          <Button onClick={actions.onChoose} disabled={busy}>
            Choose the archive
          </Button>
          <TakeoutLink />
        </div>
        <ErrorLine text={pickError ?? null} className={styles.error} />
        <Refused lines={status?.refused ?? []} />
      </div>
    );
  }
  const moved = status ? movedFile(status) : undefined;
  return (
    <div>
      {phase === "ready" ? (
        <p>{archiveLine(status)}</p>
      ) : (
        <p className={styles.intro}>
          Download your mail, contacts, and calendars from Google Takeout, then choose its files here. A big export
          comes as several files: choose each one you want brought in.
        </p>
      )}
      <ChosenFiles files={files} busy={busy || phase === "running"} onRemove={actions.onRemove} />
      <OfferLine offered={status.offered} busy={busy} onAdd={actions.onAddOffered} />
      {moved && (
        // GM-01.13: moved or deleted since it was chosen. Name it, and offer
        // to choose it again or forget the archive.
        <ErrorLine text={missingArchiveLine(moved.name)} className={styles.error} />
      )}
      {phase !== "ready" && status.gaps.length > 0 && (
        <RefusedLine text={gapLine(status.gaps)} />
      )}
      <Refused lines={status.refused} />
      <ErrorLine text={pickError ?? null} className={styles.error} />
      <ReadState status={status} busy={busy} actions={actions} moved={Boolean(moved)} />
    </div>
  );
}

/** The read's state under the list, and the buttons that go with it. */
function ReadState({
  status,
  busy,
  actions,
  moved,
}: {
  status: PrepareStatus;
  busy: boolean;
  actions: BringActions;
  moved: boolean;
}) {
  const phase = status.phase;
  const add = (
    <Button onClick={actions.onChoose} disabled={busy}>
      {moved ? "Choose it again" : "Add more files"}
    </Button>
  );
  const forget = (
    <Button onClick={actions.onForget} disabled={busy}>
      Forget this archive
    </Button>
  );
  if (phase === "running") {
    return (
      <p role="status" className={chosenStyles.buttons}>
        {status.total > 0 ? `Reading the archive… ${percent(status.done, status.total)}` : "Reading the archive…"}
      </p>
    );
  }
  if (phase === "paused") {
    return (
      <div className={chosenStyles.buttons}>
        <p>Reading paused. Resume continues from the messages already counted.</p>
        <Button variant="primary" onClick={actions.onResume} disabled={busy}>
          Resume
        </Button>
      </div>
    );
  }
  if (phase === "failed") {
    return (
      <>
        <ErrorLine text={status.message} className={styles.error} />
        <div className={`${styles.useRow} ${chosenStyles.buttons}`}>
          <Button variant="primary" onClick={actions.onRead} disabled={busy}>
            Try again
          </Button>
          {add}
          {forget}
        </div>
      </>
    );
  }
  if (phase === "ready") {
    return (
      <>
        {(status.readingNew || status.replace?.reading) && (
          <p role="status" className={chosenStyles.foot}>
            {status.replace?.reading ? "Reading every file again, for the new mail…" : "Reading the new files…"}
          </p>
        )}
        <div className={`${styles.useRow} ${chosenStyles.buttons}`}>
          {add}
          {forget}
        </div>
      </>
    );
  }
  const count = status.files.length;
  return (
    <>
      <div className={`${styles.useRow} ${chosenStyles.buttons}`}>
        <Button variant="primary" onClick={actions.onRead} disabled={busy || moved}>
          {status.gaps.length > 0 ? "Read anyway" : count === 1 ? "Read this file" : `Read ${count} files`}
        </Button>
        {add}
        <TakeoutLink />
      </div>
      <p className={chosenStyles.foot}>Read-only. Nothing is read until you press Read, and the files are not changed.</p>
    </>
  );
}

/**
 * gm-prepare-files-replace: another export's mail added after the read asks
 * first, over whichever step is open (D-GM-152). Keeping changes nothing;
 * replacing reads every file again and forgets the old export's (D-GM-166).
 */
export function ReplaceMailDialog({
  status,
  busy,
  onKeep,
  onReplace,
}: {
  status: PrepareStatus | null;
  busy: boolean;
  onKeep: () => void;
  onReplace: () => void;
}) {
  const replace = status?.replace;
  if (!replace || replace.reading) return null;
  return (
    <ConfirmDialog
      title="Replace your mail?"
      tone="primary"
      confirmLabel="Replace and read again"
      cancelLabel="Keep my mail"
      busy={busy}
      onConfirm={onReplace}
      onCancel={onKeep}
    >
      <p>
        {replace.name} holds mail from another export. Mail comes from one export, so its mail would replace the{" "}
        {counted(replace.messages, "message", "messages")} read from {replace.export}, and every file is read again.
      </p>
      <p className={chosenStyles.foot}>The files and Gmail are not changed.</p>
    </ConfirmDialog>
  );
}

/** Why files were refused, each on its own line (D-GM-151, D-GM-157). */
function Refused({ lines }: { lines: string[] }) {
  return (
    <>
      {lines.map((line) => (
        <RefusedLine key={line} text={line} />
      ))}
    </>
  );
}

function TakeoutLink() {
  return (
    <Button size="small" onClick={() => void openWebAddress(TAKEOUT_PAGE)}>
      Open Google Takeout
      <Icon name="external" />
    </Button>
  );
}
