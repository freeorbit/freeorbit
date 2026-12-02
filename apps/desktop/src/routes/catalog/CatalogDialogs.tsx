import type { PluginCatalogCopy } from "@freeorbit/plugin-client";
import { ConfirmDialog, ConsequenceList, ErrorLine, OptionCard } from "@freeorbit/ui-kit";

import text from "../../parts/DialogText.module.css";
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
      <p className={text.lead}>{copy?.uninstallLead}</p>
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
      <ErrorLine text={error} className={text.error} />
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
      <p className={text.lead}>
        This cannot be undone. If you want to come back to this move later, back it up first in Settings, under Data.
      </p>
      <ConsequenceList tone="danger" label="Deleted from this computer">
        {(copy?.deleted ?? []).map((line) => (
          <li key={line}>{line}</li>
        ))}
      </ConsequenceList>
      <ConsequenceList tone="kept" label="Not deleted">
        {(copy?.kept ?? []).map((line) => (
          <li key={line}>{line}</li>
        ))}
      </ConsequenceList>
      <ErrorLine text={error} className={text.error} />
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
    <OptionCard name="uninstall" value={title} checked={checked} title={title} onPick={onSelect}>
      <span className={styles.choiceDetail}>{detail}</span>
    </OptionCard>
  );
}
