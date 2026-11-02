import type { PluginCatalogCopy } from "@dealphabet/plugin-client";
import { ConfirmDialog, ErrorLine } from "@dealphabet/ui-kit";

import styles from "./Catalog.module.css";

/** Confirms an uninstall, and asks whether the saved data goes too (APP-07). */
export function UninstallDialog({
  name,
  copy,
  deleteToo,
  busy,
  error,
  onDeleteToo,
  onConfirm,
  onCancel,
}: {
  name: string;
  copy: Required<PluginCatalogCopy> | null;
  deleteToo: boolean;
  busy: boolean;
  error: string | null;
  onDeleteToo: (deleteToo: boolean) => void;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  return (
    <ConfirmDialog title={`Uninstall ${name}?`} confirmLabel="Uninstall" busy={busy} onConfirm={onConfirm} onCancel={onCancel}>
      <p className={styles.dialogLead}>{copy?.uninstallLead}</p>
      <div className={styles.options} role="radiogroup" aria-label="What happens to saved data">
        <Choice
          checked={!deleteToo}
          title="Keep my data"
          detail={copy?.keepData ?? ""}
          onSelect={() => onDeleteToo(false)}
        />
        <Choice
          checked={deleteToo}
          title="Delete my data too"
          detail={copy?.deleteData ?? ""}
          onSelect={() => onDeleteToo(true)}
        />
      </div>
      <ErrorLine text={error} className={styles.error} />
    </ConfirmDialog>
  );
}

/** Confirms deleting a plugin's data, with what goes and what stays (APP-08). */
export function DeleteDialog({
  name,
  copy,
  busy,
  error,
  onConfirm,
  onCancel,
}: {
  name: string;
  copy: Required<PluginCatalogCopy> | null;
  busy: boolean;
  error: string | null;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  return (
    <ConfirmDialog title={`Delete ${name} data?`} confirmLabel="Delete data" busy={busy} onConfirm={onConfirm} onCancel={onCancel}>
      <p className={styles.dialogLead}>
        This cannot be undone. If you want to come back to this move later, back it up first in Settings.
      </p>
      <p className={styles.removedLabel}>Deleted from this computer</p>
      <ul className={styles.consequence}>
        {(copy?.deleted ?? []).map((line) => (
          <li key={line}>{line}</li>
        ))}
      </ul>
      <p className={styles.keptLabel}>Not deleted</p>
      <ul className={styles.consequence}>
        {(copy?.kept ?? []).map((line) => (
          <li key={line}>{line}</li>
        ))}
      </ul>
      <ErrorLine text={error} className={styles.error} />
    </ConfirmDialog>
  );
}

function Choice({
  checked,
  title,
  detail,
  onSelect,
}: {
  checked: boolean;
  title: string;
  detail: string;
  onSelect: () => void;
}) {
  return (
    <label className={checked ? `${styles.choice} ${styles.choiceOn}` : styles.choice}>
      <input type="radio" checked={checked} onChange={onSelect} />
      <span>
        <span className={styles.choiceTitle}>{title}</span>
        <span className={styles.choiceDetail}>{detail}</span>
      </span>
    </label>
  );
}
