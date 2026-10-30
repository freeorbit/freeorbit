import type { PrepareStatus } from "@dealphabet/plugin-client";
import { Button } from "@dealphabet/ui-kit";

import { StepHelp } from "../StepHelp.tsx";
import { archiveLine, fileSizeLabel, percent } from "../format.ts";
import styles from "./Prepare.module.css";

// gm-prepare: bring in a Takeout archive and read it (GM-01). In advanced
// mode it sits inside the "From a Takeout archive" box (GM-26).
export function Bring({
  embedded = false,
  status,
  busy,
  onChoose,
  onRead,
  onForget,
  onResume,
}: {
  /** Inside the advanced-mode step, which has its own help and title. */
  embedded?: boolean;
  status: PrepareStatus | null;
  busy: boolean;
  onChoose: () => void;
  onRead: () => void;
  onForget: () => void;
  onResume: () => void;
}) {
  const phase = status?.phase ?? "none";
  return (
    <div>
      {embedded ? (
        <p className={styles.intro}>
          Download your mail, contacts, and calendars from Google Takeout, then pick the file here. A snapshot of the
          day you export.
        </p>
      ) : (
        <>
          <StepHelp stepId="prepare.connect">
            The archive is read-only. It reads message headers, contacts, and calendars. The file and Gmail are not
            changed.
          </StepHelp>
          <h2 className={styles.detailTitle}>Bring in your Takeout</h2>
          <p className={styles.intro}>
            This reads a Google Takeout archive you already downloaded. It is read-only. The file stays where it is,
            and Gmail is not changed.
          </p>
          <p className={styles.intro}>
            It reads message headers, enough to measure the mailbox and to find services later, plus contacts and
            calendars.
          </p>
        </>
      )}
      {phase === "none" && (
        <Button variant="primary" onClick={onChoose} disabled={busy}>
          Choose a Takeout archive
        </Button>
      )}
      {phase === "noted" && status && (
        <>
          <p>
            {status.fileName}, {fileSizeLabel(status.fileBytes, status.fileParts)}. The archive has not been read yet.
          </p>
          <div className={styles.useRow}>
            <Button variant="primary" onClick={onRead} disabled={busy}>
              Read this archive
            </Button>
            <Button onClick={onForget} disabled={busy}>
              Forget this archive
            </Button>
          </div>
        </>
      )}
      {phase === "running" && status && (
        <p role="status">
          {status.total > 0
            ? `Reading the archive… ${percent(status.done, status.total)}`
            : "Reading the archive…"}
        </p>
      )}
      {phase === "paused" && (
        <>
          <p>Reading paused. Resume continues from the messages already counted.</p>
          <Button variant="primary" onClick={onResume} disabled={busy}>
            Resume
          </Button>
        </>
      )}
      {phase === "failed" && status && (
        <>
          <p role="alert" className={styles.error}>
            {status.message}
          </p>
          <div className={styles.useRow}>
            <Button variant="primary" onClick={onRead} disabled={busy}>
              Try again
            </Button>
            <Button onClick={onForget} disabled={busy}>
              Forget this archive
            </Button>
          </div>
        </>
      )}
      {phase === "ready" && status && (
        <>
          <p>{archiveLine(status)}</p>
          <div className={styles.useRow}>
            <Button onClick={onChoose} disabled={busy}>
              Choose a different archive
            </Button>
            <Button onClick={onForget} disabled={busy}>
              Forget this archive
            </Button>
          </div>
        </>
      )}
    </div>
  );
}

