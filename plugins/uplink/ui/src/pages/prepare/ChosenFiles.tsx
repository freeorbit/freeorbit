import type { ChosenFile, OfferedArchiveFile } from "@freeorbit/plugin-client";
import { Button, Tooltip } from "@freeorbit/ui-kit";

import { formatBytes } from "@freeorbit/plugin-client/format";

import { kindsLabel, offerLine } from "../../text/format.ts";
import styles from "./ChosenFiles.module.css";

/**
 * gm-prepare-files: each chosen Takeout file with what it holds and its
 * size (D-GM-149, D-GM-154). A file not read yet can be removed; one read
 * comes off only by forgetting the archive (D-GM-152).
 */
export function ChosenFiles({
  files,
  busy,
  onRemove,
}: {
  files: ChosenFile[];
  busy: boolean;
  onRemove: (entry: number) => void;
}) {
  return (
    <div className={styles.files}>
      <div className={`${styles.row} ${styles.head}`}>
        <span>File</span>
        <span>Holds</span>
        <span>Size</span>
        <span />
      </div>
      {files.map((file) => (
        <div key={file.entry} className={styles.row}>
          <Tooltip text={file.name}>
            <span className={styles.name} tabIndex={0}>
              {file.name}
            </span>
          </Tooltip>
          <span className={styles.cell}>{file.missing ? "Moved or deleted" : kindsLabel(file.kinds)}</span>
          <span className={styles.cell}>{file.missing ? "" : formatBytes(file.bytes)}</span>
          <span className={styles.action}>
            {!file.read && (
              <Button size="small" onClick={() => onRemove(file.entry)} disabled={busy}>
                Remove
              </Button>
            )}
          </span>
        </div>
      ))}
    </div>
  );
}

/** The export's other files beside the chosen ones, added only on the user's word (D-GM-153). */
export function OfferLine({
  offered,
  busy,
  onAdd,
}: {
  offered: OfferedArchiveFile[];
  busy: boolean;
  onAdd: () => void;
}) {
  if (offered.length === 0) return null;
  return (
    <div className={styles.offer}>
      <span>{offerLine(offered)}</span>
      <Button size="small" onClick={onAdd} disabled={busy}>
        {offered.length === 1 ? "Add it" : "Add them"}
      </Button>
    </div>
  );
}

/** A refused file or a part left out, with a "!" mark (D-GM-150, D-GM-151). */
export function RefusedLine({ text }: { text: string }) {
  return (
    <p role="alert" className={styles.refused}>
      <span className={styles.mark} aria-hidden="true">
        !
      </span>
      <span>{text}</span>
    </p>
  );
}

export { styles as chosenStyles };
