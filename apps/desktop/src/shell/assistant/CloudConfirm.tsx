import { useState, type ReactNode } from "react";

import { commands, errorText, unwrap, type ModelChoice } from "@freeorbit/plugin-client";
import { ConfirmDialog, Inset } from "@freeorbit/ui-kit";

import styles from "./CloudConfirm.module.css";

/**
 * app-confirm-cloud. APP-14: the first time a model at an address is chosen.
 * Staying is the main action, and Escape or a click outside also stays.
 * Claude was confirmed when it was connected (APP-44), so it is not asked again.
 */
export function useCloudConfirm(onError: (text: string) => void): {
  choose: (choice: ModelChoice | undefined, apply: () => void) => void;
  dialog: ReactNode;
} {
  const [pending, setPending] = useState<{ host: string; apply: () => void } | null>(null);

  const choose = (choice: ModelChoice | undefined, apply: () => void) => {
    if (!choice?.cloud || choice.id === "claude") {
      apply();
      return;
    }
    unwrap(commands.cloudService()).then(
      (service) => {
        if (service.confirmed) apply();
        else setPending({ host: service.host ?? "the cloud service", apply });
      },
      (err: unknown) => onError(errorText(err)),
    );
  };

  const use = (apply: () => void) => {
    setPending(null);
    unwrap(commands.confirmCloud()).then(apply, (err: unknown) => onError(errorText(err)));
  };

  const dialog = pending && (
    <ConfirmDialog
      title="Use a cloud model?"
      tone="primary"
      confirmLabel="Stay on this computer"
      cancelLabel="Use cloud"
      onConfirm={() => setPending(null)}
      onCancel={() => use(pending.apply)}
      onDismiss={() => setPending(null)}
    >
      <p>What you ask, and anything a button adds to your question, leaves this computer and goes to {pending.host}.</p>
      <Inset className={styles.kept}>
        <p>Still stays here: everything you do not ask about or add.</p>
        <p>You can switch back to This computer at any time.</p>
      </Inset>
    </ConfirmDialog>
  );

  return { choose, dialog };
}
