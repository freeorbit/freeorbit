import type { PrepareStatus } from "@freeorbit/plugin-client";
import { openWebAddress, percent } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon } from "@freeorbit/ui-kit";

import { archiveLine, fileSizeLabel, missingArchiveLine } from "../../text/format.ts";
import { TAKEOUT_PAGE } from "../../plugin.ts";
import styles from "./Prepare.module.css";

// gm-prepare-imap: bring in a Takeout archive and read it (GM-01), inside
// the "From a Takeout archive" box of the first step (GM-26).
export function Bring({
  status,
  busy,
  pickError,
  onChoose,
  onRead,
  onForget,
  onResume,
}: {
  status: PrepareStatus | null;
  busy: boolean;
  /** Why the last pick was refused, shown beside the button. */
  pickError?: string | null;
  onChoose: () => void;
  onRead: () => void;
  onForget: () => void;
  onResume: () => void;
}) {
  const phase = status?.phase ?? "none";
  if (status?.fileMissing) {
    // GM-01.13: moved or deleted since it was picked. Name it, keep a read
    // summary in view, and offer to pick it again or forget it.
    return (
      <div>
        {phase === "ready" && <p>{archiveLine(status)}</p>}
        <ErrorLine text={missingArchiveLine(status.fileName ?? "The archive")} className={styles.error} />
        <div className={styles.useRow}>
          <Button variant="primary" onClick={onChoose} disabled={busy}>
            Choose the archive again
          </Button>
          <Button onClick={onForget} disabled={busy}>
            Forget this archive
          </Button>
        </div>
      </div>
    );
  }
  return (
    <div>
      <p className={styles.intro}>
        Download your mail, contacts, and calendars from Google Takeout, then pick the file here. A snapshot of the day
        you export.
      </p>
      {phase === "none" && (
        <div className={styles.useRow}>
          <Button onClick={onChoose} disabled={busy}>
            Choose the archive
          </Button>
          <Button size="small" onClick={() => void openWebAddress(TAKEOUT_PAGE)}>
            Open Google Takeout
            <Icon name="external" />
          </Button>
        </div>
      )}
      {phase === "none" && <ErrorLine text={pickError ?? null} className={styles.error} />}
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
          <ErrorLine text={status.message} className={styles.error} />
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

