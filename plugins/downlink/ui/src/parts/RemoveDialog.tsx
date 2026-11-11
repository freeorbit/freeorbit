import { useEffect, useState } from "react";

import { commands, type DownlinkRemoval, type DownlinkTarget, errorText, unwrap, useAction } from "@freeorbit/plugin-client";
import { ConfirmDialog, ErrorLine } from "@freeorbit/ui-kit";

import { exportRequests } from "../pages/requests/exportRequests.ts";
import { removeLines } from "../text/removeLines.ts";
import styles from "./RemoveDialog.module.css";

/**
 * dr-confirm-remove: says what goes before anything does (DR-04, DR-17).
 * Export first saves what is about to go and leaves the dialog open.
 */
export function RemoveDialog({ target, onCancel, onRemoved }: { target: DownlinkTarget; onCancel: () => void; onRemoved: (removal: DownlinkRemoval) => void }) {
  const [removal, setRemoval] = useState<DownlinkRemoval | null>(null);
  const [saved, setSaved] = useState(false);
  const { busy, error, setError, run } = useAction();

  useEffect(() => {
    unwrap(commands.downlinkRemoval(target))
      .then(setRemoval)
      .catch((err) => setError(errorText(err)));
  }, [target]);

  // A lookup that failed still shows Keep it, so the dialog can be closed (ERR-014).
  if (!removal) {
    return error ? (
      <ConfirmDialog title="This cannot be removed" confirmLabel="Remove" cancelLabel="Keep it" confirmDisabled onConfirm={() => undefined} onCancel={onCancel}>
        <ErrorLine text={error} />
      </ConfirmDialog>
    ) : null;
  }
  const lines = removeLines(removal);
  return (
    <ConfirmDialog
      title={lines.title}
      confirmLabel="Remove"
      cancelLabel="Keep it"
      tone="danger"
      busy={busy}
      extra={
        lines.canExport
          ? { label: saved ? "Exported" : "Export first", onClick: () => void run(async () => setSaved((await exportRequests(target, `Downlink - ${removal.company}`)) !== null)) }
          : undefined
      }
      onConfirm={() =>
        void run(async () => {
          await unwrap(commands.downlinkRemove(target));
          onRemoved(removal);
        })
      }
      onCancel={onCancel}
    >
      <p className={styles.body}>{lines.body}</p>
      <p className={styles.note}>{lines.note}</p>
      <ErrorLine text={error} />
    </ConfirmDialog>
  );
}
