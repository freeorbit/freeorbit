import { useEffect, type ReactNode } from "react";

import { Button } from "./Button.tsx";
import styles from "./ConfirmDialog.module.css";

/**
 * A confirmation over the screen, with the consequence in the body.
 * Cancel is the quiet action. Confirm is the filled danger action, or the
 * accent action with `tone="primary"` when nothing is deleted.
 */
export function ConfirmDialog({
  title,
  children,
  confirmLabel,
  cancelLabel = "Cancel",
  busy = false,
  tone = "danger",
  onConfirm,
  onCancel,
}: {
  title: string;
  children: ReactNode;
  confirmLabel: ReactNode;
  /** Null leaves only the confirm button, for a dialog with nothing to cancel. */
  cancelLabel?: string | null;
  busy?: boolean;
  tone?: "danger" | "primary";
  onConfirm: () => void;
  onCancel: () => void;
}) {
  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (event.key === "Escape" && !busy) onCancel();
    }
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [busy, onCancel]);

  return (
    <div
      className={styles.overlay}
      onMouseDown={(event) => {
        if (event.target === event.currentTarget && !busy) onCancel();
      }}
    >
      <div
        className={styles.dialog}
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="confirm-title"
      >
        <h2 id="confirm-title" className={styles.title}>
          {title}
        </h2>
        {children}
        <div className={styles.actions}>
          {cancelLabel !== null && (
            <Button onClick={onCancel} disabled={busy}>
              {cancelLabel}
            </Button>
          )}
          <Button variant={tone === "primary" ? "primary" : "dangerSolid"} onClick={onConfirm} disabled={busy}>
            {confirmLabel}
          </Button>
        </div>
      </div>
    </div>
  );
}
