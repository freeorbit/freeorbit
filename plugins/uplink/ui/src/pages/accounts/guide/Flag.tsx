import { useState } from "react";

import { commands, unwrap, useAction, type GuideTab, type GuideWhich, type TaskId } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ErrorLine, TextArea } from "@freeorbit/ui-kit";

import styles from "./ServiceGuide.module.css";

/**
 * Where a flagged guide is listed, as its mark and dialog say it (UI-013): a
 * found guide not checked yet stays in Review, and ours behind the user's own
 * guide is not listed (D-GM-129).
 */
export function listedLine(tab: GuideTab, which: GuideWhich): string {
  if (which === "found" && !tab.found?.checked) return "It stays in Review until you check it.";
  if (which === "ours" && tab.own) return "Your own guide is shown first, so it is not listed in Check existing.";
  return "It is listed in Check existing, so a check can look for newer steps.";
}

/** Whether this guide on the tab is the one the user flagged. */
export function flagged(tab: GuideTab, which: GuideWhich): boolean {
  return tab.flag?.which === which;
}

// gm-accounts-flagged. A flagged guide's mark, with its reason, which shows
// here and nowhere else (GM-39.2, D-GM-128).
export function FlagMark({
  organization,
  tab,
  which,
  onChanged,
}: {
  organization: string;
  tab: GuideTab;
  which: GuideWhich;
  onChanged: () => void;
}) {
  const { busy, error, run } = useAction();
  if (!tab.flag || tab.flag.which !== which) return null;
  const reason = tab.flag.reason;
  return (
    <>
      <div className={styles.foundMark}>
        <span>{reason ? `You flagged this guide: “${reason}”` : "You flagged this guide as wrong."}</span>
        <Button
          variant="text"
          size="small"
          className={styles.flagEnd}
          disabled={busy}
          onClick={() =>
            void run(async () => {
              await unwrap(commands.uplinkUnflagGuide(organization, tab.id as TaskId));
              onChanged();
            })
          }
        >
          Remove the flag
        </Button>
      </div>
      <p className={styles.mine}>{listedLine(tab, which)} Your reason stays on this computer and is never sent.</p>
      <ErrorLine text={error} />
    </>
  );
}

// gm-accounts-flag. Flag as wrong, at the end of a guide's sources line, and
// its dialog with an optional reason (GM-39.2, GM-39.10). Never on the user's
// own guide.
export function FlagButton({
  organization,
  name,
  tab,
  which,
  onChanged,
}: {
  organization: string;
  name: string;
  tab: GuideTab;
  which: GuideWhich;
  onChanged: () => void;
}) {
  const [open, setOpen] = useState(false);
  const [reason, setReason] = useState("");
  const { busy, error, run } = useAction();
  if (flagged(tab, which)) return null;
  return (
    <>
      <Button variant="text" size="small" onClick={() => setOpen(true)}>
        Flag as wrong
      </Button>
      {open && (
        <ConfirmDialog
          title={`Flag ${name}'s ${tab.label} guide as wrong?`}
          tone="primary"
          confirmLabel="Flag as wrong"
          busy={busy}
          onConfirm={() =>
            void run(async () => {
              await unwrap(commands.uplinkFlagGuide(organization, tab.id as TaskId, which, reason.trim() || null));
              setOpen(false);
              setReason("");
              onChanged();
            })
          }
          onCancel={() => setOpen(false)}
        >
          <p>
            It stays on {name} as it is. {listedLine(tab, which)}
          </p>
          <TextArea
            aria-label="What is wrong"
            className={styles.flagReason}
            rows={3}
            value={reason}
            maxLength={500}
            onChange={(event) => setReason(event.target.value)}
          />
          <p className={styles.mine}>What is wrong, if you want to say. It stays on this computer and is never sent.</p>
          <ErrorLine text={error} />
        </ConfirmDialog>
      )}
    </>
  );
}
