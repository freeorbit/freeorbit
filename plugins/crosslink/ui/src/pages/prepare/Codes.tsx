import { useState } from "react";

import { commands, CROSSLINK_MANAGER_CODES, CROSSLINK_OWN, type CrosslinkAuthenticator, unwrap, type useAction } from "@freeorbit/plugin-client";
import { Button, OptionCard } from "@freeorbit/ui-kit";

import { StepHelp } from "../../parts/StepHelp.tsx";
import { Facts } from "../../parts/Facts.tsx";
import { codesReason, snapshotLine } from "../../text/lines.ts";
import type { PrepareView } from "./Prepare.tsx";
import styles from "./Prepare.module.css";

type Action = ReturnType<typeof useAction>;

const FACTS: { key: keyof Pick<CrosslinkAuthenticator, "runsOn" | "openSource" | "backup" | "takesFrom">; label: string }[] = [
  { key: "runsOn", label: "Runs on" },
  { key: "openSource", label: "Open source" },
  { key: "backup", label: "Backup" },
  { key: "takesFrom", label: "Takes codes from" },
];

/**
 * Where codes go (pw-prepare-codes): a separate authenticator, or the
 * manager's own codes when it holds them, with the trade-off in plain words
 * (PW-11, D-PW-002).
 */
export function Codes({ view, action }: { view: PrepareView; action: Action }) {
  const { offer, overview, sources } = view;
  const { choice, managerName, managerHoldsCodes } = overview.prepare;
  const [selected, setSelected] = useState<string | null>(choice.codesTo ?? null);
  const shipped = offer.managers.find((m) => m.id === choice.managerId);
  const ownManager = choice.managerId === CROSSLINK_OWN;
  const chosenName =
    selected === CROSSLINK_MANAGER_CODES ? (managerName ? `${managerName}'s own codes` : null) : (offer.authenticators.find((a) => a.id === selected)?.name ?? null);
  const reason = codesReason(sources, offer.products);

  return (
    <div className={styles.choose}>
      <div className={styles.titleRow}>
        <h2 className={styles.detailTitle}>Where codes go</h2>
      </div>
      <StepHelp stepId="prepare.codes" title="About where codes go">
        Kept apart, losing one app does not lose both your passwords and your codes. Kept together, there is one app to look after. Both are sound. You can change this later, and codes already moved say where they went.
      </StepHelp>
      <div className={styles.list} role="radiogroup" aria-label="Where codes go">
        {offer.authenticators.map((app) => (
          <OptionCard key={app.id} name="codes" value={app.id} checked={selected === app.id} title={app.name} detail="A separate app" onPick={setSelected}>
            <Facts facts={FACTS} row={app} />
          </OptionCard>
        ))}
        {managerHoldsCodes && managerName && (
          <OptionCard name="codes" value={CROSSLINK_MANAGER_CODES} checked={selected === CROSSLINK_MANAGER_CODES} title={`${managerName}'s own codes`} detail="With your passwords" onPick={setSelected}>
            <Facts
              facts={[
                { key: "plan", label: "Plan needed" },
                { key: "backup", label: "Backup" },
              ]}
              row={{
                // PW-11.4: a paid plan is named with its price.
                plan: ownManager ? "Check that your plan holds codes" : (shipped?.codesPlan ?? "Any, free included"),
                backup: "With your vault",
              }}
            />
          </OptionCard>
        )}
      </div>
      <p className={styles.snapshot}>{snapshotLine("authenticator list", offer.authenticators)}</p>
      <div className={styles.useRow}>
        <Button
          variant="primary"
          disabled={!chosenName || selected === choice.codesTo || action.busy}
          onClick={() => void action.run(() => unwrap(commands.crosslinkPickCodes(selected ?? "")))}
        >
          {chosenName ? `Use ${chosenName}` : "Pick one first"}
        </Button>
        {reason && <span>{reason}</span>}
      </div>
    </div>
  );
}
