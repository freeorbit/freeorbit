import { useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";

import { commands, unwrap, type Setup as SetupState } from "@dealphabet/plugin-client";
import { Button, Pill } from "@dealphabet/ui-kit";

import { StepHelp } from "../StepHelp.tsx";
import styles from "./Setup.module.css";

// gm-prepare-setup, gm-prepare-setup-refused, gm-prepare-own-domain (GM-06, GM-24).
// Nothing is kept until "Use this address", so leaving the step is the pause.
export function Setup({
  setup,
  advanced,
  onChange,
  onChooseProvider,
}: {
  setup: SetupState | null;
  advanced: boolean;
  onChange: (next: SetupState | null) => void;
  onChooseProvider: () => void;
}) {
  const [draft, setDraft] = useState("");
  const [editing, setEditing] = useState(false);
  const [refused, setRefused] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  if (!setup) {
    return (
      <div>
        <h2 className={styles.title}>Set up the new account</h2>
        <p className={styles.intro}>Pick a provider first. The setup steps match the one you pick.</p>
        <Button variant="primary" onClick={onChooseProvider}>
          Choose a provider
        </Button>
      </div>
    );
  }

  const site = setup.siteName;
  const kept = setup.address;
  const asking = !kept || editing;

  async function use() {
    setBusy(true);
    setError(null);
    try {
      const result = await unwrap(commands.gmailUseAddress(draft));
      setRefused(result.refused);
      onChange(result.setup);
      if (!result.refused) {
        setEditing(false);
        setDraft("");
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className={styles.pane}>
      <div className={styles.head}>
        <h2 className={styles.title}>Set up the new account</h2>
        <span className={styles.forProvider}>For {setup.providerName}</span>
      </div>
      <StepHelp stepId="prepare.setup" title="About setting up the new account">
        {`You create the account on ${site}'s site: pick an address and a plan. This app cannot create it for you, pay, or pass ${site}'s identity checks. Come back when you can sign in to the new mailbox. You can leave now and pick up here later.`}
      </StepHelp>

      <ol className={styles.steps}>
        <li className={styles.step}>
          <span className={styles.badge} aria-hidden="true">
            1
          </span>
          <div className={styles.body}>
            <p className={styles.line}>Open the signup page in your browser.</p>
            <button
              type="button"
              className={styles.link}
              title={setup.signup}
              onClick={() => void openUrl(setup.signup)}
            >
              Open {site}'s signup page<span aria-hidden="true"> ↗</span>
            </button>
          </div>
        </li>
        <li className={styles.step}>
          <span className={styles.badge} aria-hidden="true">
            2
          </span>
          <div className={styles.body}>
            <p className={styles.line}>Pick an address and a plan, and create the account.</p>
            <p className={styles.quiet}>{setup.signupNote}</p>
            {advanced && (
              <div className={styles.ownDomain}>
                <div className={styles.ownDomainHead}>
                  <span>Using your own domain</span>
                  <Pill>Advanced</Pill>
                </div>
                <p>
                  Add the domain in {site}'s settings, and change its DNS records at your registrar. Registering the
                  domain and changing DNS happen there. This app does not do either.
                </p>
              </div>
            )}
          </div>
        </li>
        <li className={styles.step}>
          <span className={styles.badge} aria-hidden="true">
            3
          </span>
          <div className={styles.body}>
            {asking ? (
              <>
                <p className={styles.line}>Enter the new address.</p>
                <form
                  className={styles.useRow}
                  onSubmit={(event) => {
                    event.preventDefault();
                    if (draft.trim() && !busy && !refused) void use();
                  }}
                >
                  <input
                    className={refused ? `${styles.field} ${styles.refused}` : styles.field}
                    type="text"
                    inputMode="email"
                    autoComplete="off"
                    spellCheck={false}
                    aria-label="New address"
                    aria-invalid={refused ? true : undefined}
                    placeholder={setup.example}
                    value={draft}
                    onChange={(event) => {
                      setDraft(event.target.value);
                      setRefused(null);
                    }}
                  />
                  <Button type="submit" variant="primary" disabled={!draft.trim() || busy || Boolean(refused)}>
                    Use this address
                  </Button>
                  {kept && (
                    <Button
                      onClick={() => {
                        setEditing(false);
                        setDraft("");
                        setRefused(null);
                      }}
                    >
                      Cancel
                    </Button>
                  )}
                </form>
                {refused ? (
                  <p className={styles.refusedLine} role="alert">
                    <span className={styles.mark} aria-hidden="true">
                      !
                    </span>
                    {refused}
                  </p>
                ) : (
                  <p className={styles.quiet}>
                    {advanced ? `The address ${site} gave you, or one on your own domain.` : `The address ${site} gave you.`}
                  </p>
                )}
              </>
            ) : (
              <>
                <p className={styles.line}>The new address</p>
                <div className={styles.useRow}>
                  <span className={styles.kept}>{kept.address}</span>
                  <Button
                    onClick={() => {
                      setEditing(true);
                      setDraft(kept.address);
                    }}
                  >
                    Change
                  </Button>
                </div>
                {!kept.sameProvider && (
                  <p className={styles.quiet}>Entered when {kept.providerName} was picked. It is kept.</p>
                )}
              </>
            )}
          </div>
        </li>
      </ol>

      {error && (
        <p role="alert" className={styles.error}>
          {error}
        </p>
      )}

      <div className={styles.after}>
        <div className={styles.afterLabel}>After this step</div>
        <p>
          Move copies your mail, contacts, and calendar to this address, and forwards new Gmail to it. Nothing is sent
          to it until you start those steps.
        </p>
      </div>
    </div>
  );
}
