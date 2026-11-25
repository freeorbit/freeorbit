import { useState } from "react";

import { unwrap, useAction } from "@freeorbit/plugin-client";
import { commands, type ShipRow, type ShipWritten } from "@freeorbit/plugin-client/dev-bindings";
import { ConfirmDialog, ErrorLine, Pill, Rows, SelectableRow, Status } from "@freeorbit/ui-kit";
import { counted } from "@freeorbit/ui-kit/format";

import { ShipFile } from "./ShipFile.tsx";
import { changeLabel, changeState, folderOf } from "./shipList.ts";
import styles from "./Ship.module.css";

// gm-guides-ship-many. One preview for several services (GM-41.15, D-GM-157):
// each file as new, changed, or date only, one opened at a time beside the
// file it replaces, then all written. Each is checked first; the ones that
// pass are written whole, and each that fails is named with why (D-GM-159).
export function ShipMany({ repo, rows, onClose }: { repo: string; rows: ShipRow[]; onClose: (wrote: boolean) => void }) {
  const [open, setOpen] = useState(rows[0]?.organization ?? "");
  const [done, setDone] = useState<ShipWritten[] | null>(null);
  const { busy, error, run } = useAction();
  const shown = rows.find((row) => row.organization === open)?.preview ?? null;
  const files = new Set(rows.map((row) => row.preview?.fileName)).size;

  if (done) {
    const failed = done.filter((item) => item.problem);
    return (
      <ConfirmDialog
        title={`${counted(done.length - failed.length, "file is", "files are")} written`}
        tone="primary"
        confirmLabel="Done"
        cancelLabel={null}
        onConfirm={() => onClose(true)}
        onCancel={() => onClose(true)}
      >
        <p className={styles.secondary}>Nothing is committed. Land them on a branch by pull request; the app shows them after a rebuild.</p>
        {failed.map((item) => (
          <p key={item.organization} className={styles.failed}>
            {item.name}: {item.problem}
          </p>
        ))}
      </ConfirmDialog>
    );
  }

  return (
    <ConfirmDialog
      title={`Add ${counted(rows.length, "service", "services")} to the shipped catalog?`}
      aside={<Pill tone="accent">Developer build</Pill>}
      width="960px"
      tone="primary"
      busy={busy}
      confirmLabel={`Write ${counted(files, "file", "files")}`}
      onConfirm={() =>
        void run(async () => {
          const items = rows.flatMap((row) => (row.preview ? [{ organization: row.organization, before: row.preview.before }] : []));
          setDone(await unwrap(commands.uplinkShipWrite(items)));
        })
      }
      onCancel={() => onClose(false)}
    >
      <p className={styles.secondary}>
        Writes {counted(files, "file", "files")} in <strong>{folderOf(rows[0]?.preview?.path ?? "")}</strong> in your repository copy at {repo}.
        Nothing is committed: land them on a branch by pull request.
      </p>
      <div className={styles.many}>
        <Rows className={styles.manyList} role="listbox" aria-label="Files">
          {rows.map((row) => (
            <SelectableRow
              key={row.organization}
              flat
              title={row.preview?.fileName ?? row.name}
              trailing={
                row.preview && <Status state={changeState(row.preview.change)}>{changeLabel(row.preview.change)}</Status>
              }
              selected={row.organization === open}
              onSelect={() => setOpen(row.organization)}
            />
          ))}
        </Rows>
        <div>{shown && <ShipFile preview={shown} />}</div>
      </div>
      <ErrorLine text={error} />
    </ConfirmDialog>
  );
}
