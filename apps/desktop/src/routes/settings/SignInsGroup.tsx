import { useEffect, useState } from "react";

import { commands, unwrap, useAction, type SignIns, type SignInsRemoved } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ErrorLine, FormRow, GroupBox, insetClass, Status } from "@freeorbit/ui-kit";

import text from "../../parts/DialogText.module.css";
import { removeTitle, savedCount, signInLine, signInsNote } from "./signInsText.ts";
import styles from "./Settings.module.css";

// The Sign-ins group on app-settings-sign-ins, -none, and -refused, and its
// confirm, app-confirm-sign-ins (APP-49, D-APP-153): Remove all takes every
// sign-in the app saved in the keychain, and nothing else there.
export function SignInsGroup() {
  const [signIns, setSignIns] = useState<SignIns | null>(null);
  const [last, setLast] = useState<SignInsRemoved | null>(null);
  const [confirming, setConfirming] = useState(false);
  const { busy, error, run } = useAction();

  const load = () => void run(async () => setSignIns(await unwrap(commands.signIns())));
  useEffect(load, []);

  async function remove() {
    const ok = await run(async () => {
      setLast(await unwrap(commands.removeSignIns()));
      setSignIns(await unwrap(commands.signIns()));
    });
    if (ok) setConfirming(false);
  }

  const count = signIns?.saved.length ?? 0;
  const kept = last?.kept.length ?? 0;
  return (
    <GroupBox title="Sign-ins" icon="signIns">
      <FormRow label="Saved sign-ins" note={signIns ? signInsNote(count, last) : undefined}>
        <div className={styles.buttons}>
          {kept > 0 ? (
            <Status state="failed">{`${kept} not removed`}</Status>
          ) : (
            <span>{signIns ? savedCount(count) : "Reading the keychain list…"}</span>
          )}
          <Button size="small" variant="danger" disabled={busy || count === 0} onClick={() => setConfirming(true)}>
            Remove all
          </Button>
        </div>
        {!confirming && <ErrorLine text={error} />}
      </FormRow>
      {confirming && signIns && (
        <ConfirmDialog
          title={removeTitle(count)}
          tone="danger"
          busy={busy}
          confirmLabel={busy ? "Removing…" : "Remove sign-ins"}
          onConfirm={() => void remove()}
          onCancel={() => setConfirming(false)}
        >
          <p className={text.lead}>Freeorbit removes what it saved in this computer's keychain. Nothing else there changes.</p>
          <p className={text.removedLabel}>Removed from the keychain</p>
          <ul className={insetClass(false, text.consequence)}>
            {signIns.saved.map((signIn) => (
              <li key={signIn.id}>{signInLine(signIn)}</li>
            ))}
          </ul>
          <p className={text.plainLabel}>Until you sign in again</p>
          <ul className={insetClass(false, text.consequence)}>
            {signIns.stops.map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ul>
          <p className={text.keptLabel}>Kept</p>
          <ul className={insetClass(false, text.consequence)}>
            <li>Your data folder, your progress, and your settings</li>
          </ul>
          <ErrorLine text={error} className={text.error} />
        </ConfirmDialog>
      )}
    </GroupBox>
  );
}
