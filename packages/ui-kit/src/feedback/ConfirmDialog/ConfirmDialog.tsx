import { useEffect, type ReactNode } from "react";

import { Button } from "../../controls/Button/Button.tsx";
import styles from "./ConfirmDialog.module.css";

/**
 * A confirmation over the screen, with the consequence in the body.
 * Cancel is the quiet action. Confirm is the filled danger action, or the
 * accent action with `tone="primary"` when nothing is deleted. Escape and a
 * click outside call `onDismiss`, or Cancel when it is not given.
 */
export function ConfirmDialog({
  title,
  children,
  confirmLabel,
  cancelLabel = "Cancel",
  busy = false,
  confirmDisabled = false,
  tone = "danger",
  extra,
  head,
  onConfirm,
  onCancel,
  onDismiss = onCancel,
}: {
  title: string;
  children: ReactNode;
  confirmLabel: ReactNode;
  /** Null leaves only the confirm button, for a dialog with nothing to cancel. */
  cancelLabel?: string | null;
  busy?: boolean;
  /** Confirm waits on something not ready yet; Cancel still works. */
  confirmDisabled?: boolean;
  tone?: "danger" | "primary";
  /** A quiet action before Cancel that leaves the dialog open, such as "Export first". */
  extra?: { label: string; onClick: () => void };
  /** Shown above the title, such as two plugins' icons for a hand-over. */
  head?: ReactNode;
  onConfirm: () => void;
  onCancel: () => void;
  onDismiss?: () => void;
}) {
  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (event.key === "Escape" && !busy) onDismiss();
    }
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [busy, onDismiss]);

  return (
    <div
      className={styles.overlay}
      onMouseDown={(event) => {
        if (event.target === event.currentTarget && !busy) onDismiss();
      }}
    >
      <div
        className={styles.dialog}
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="confirm-title"
      >
        {head}
        <h2 id="confirm-title" className={styles.title}>
          {title}
        </h2>
        {children}
        <div className={styles.actions}>
          {extra && (
            <Button onClick={extra.onClick} disabled={busy}>
              {extra.label}
            </Button>
          )}
          {cancelLabel !== null && (
            <Button onClick={onCancel} disabled={busy}>
              {cancelLabel}
            </Button>
          )}
          <Button variant={tone === "primary" ? "primary" : "dangerSolid"} onClick={onConfirm} disabled={busy || confirmDisabled}>
            {confirmLabel}
          </Button>
        </div>
      </div>
    </div>
  );
}
