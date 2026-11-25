import type { ChosenFile, OfferedArchiveFile } from "@freeorbit/plugin-client";
import { Button, RefusedLine, Table, TableRow, Tooltip } from "@freeorbit/ui-kit";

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
    <Table fixed>
      <colgroup>
        <col />
        <col className={styles.holds} />
        <col className={styles.size} />
        <col className={styles.action} />
      </colgroup>
      <thead>
        <tr>
          <th>File</th>
          <th>Holds</th>
          <th>Size</th>
          <th />
        </tr>
      </thead>
      <tbody>
        {files.map((file) => (
          <TableRow key={file.entry}>
            <td className={styles.nameCell}>
              <Tooltip text={file.name}>
                <span className={styles.name} tabIndex={0}>
                  {file.name}
                </span>
              </Tooltip>
            </td>
            <td className={styles.cell}>{file.missing ? "Moved or deleted" : kindsLabel(file.kinds)}</td>
            <td className={styles.cell}>{file.missing ? "" : formatBytes(file.bytes)}</td>
            <td className={styles.act}>
              {!file.read && (
                <Button size="small" onClick={() => onRemove(file.entry)} disabled={busy}>
                  Remove
                </Button>
              )}
            </td>
          </TableRow>
        ))}
      </tbody>
    </Table>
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

/** A refused file or a part left out, under the list (D-GM-150, D-GM-151). */
export function RefusedFile({ text }: { text: string }) {
  return <RefusedLine className={styles.refused}>{text}</RefusedLine>;
}

export { styles as chosenStyles };
