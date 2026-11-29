import { createPortal } from "react-dom";
import { createContext, useContext, useEffect, type CSSProperties, type ReactNode } from "react";

import { Button } from "../../controls/Button/Button.tsx";
import styles from "./ConfirmDialog.module.css";

/** Where a dialog is drawn: in the page's main, or in place, as the gallery's samples are. */
export const DialogInPlace = createContext(false);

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
  aside,
  width,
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
  /** Shown at the end of the title's line, such as a "Developer build" pill. */
  aside?: ReactNode;
  /** A wider dialog than the default, such as `880px` for two files side by side. */
  width?: string;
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

  // Drawn in the page's main, out of any pane: a pane that is a size container,
  // as a list's item is, would hold a fixed overlay inside it and cut it (Q-149).
  // Main keeps it where frame capture reads the page.
  const inPlace = useContext(DialogInPlace);
  const dialog = (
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
        style={width ? ({ "--dialog-width": width } as CSSProperties) : undefined}
      >
        {head}
        <div className={styles.titleRow}>
          <h2 id="confirm-title" className={styles.title}>
            {title}
          </h2>
          {aside}
        </div>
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
          <Button variant={tone === "primary" ? "primary" : "dangerSolid"} onClick={onConfirm} busy={busy} disabled={confirmDisabled}>
            {confirmLabel}
          </Button>
        </div>
      </div>
    </div>
  );
  return inPlace ? dialog : createPortal(dialog, document.querySelector("main") ?? document.body);
}
