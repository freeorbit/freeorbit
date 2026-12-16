import { useState } from "react";

import {
  commands,
  CROSSLINK_OWN,
  CROSSLINK_OWN_NAME_MAX,
  type CrosslinkChoice,
  type CrosslinkManager,
  type CrosslinkOffer,
  unwrap,
  type useAction,
} from "@freeorbit/plugin-client";
import { Button, OptionCard, TextField } from "@freeorbit/ui-kit";

import { Facts } from "../../parts/Facts.tsx";
import { StepHelp } from "../../parts/StepHelp.tsx";
import { snapshotLine } from "../../text/lines.ts";
import styles from "./Prepare.module.css";

type Action = ReturnType<typeof useAction>;

/** The facts each card shows, the same for every manager (PW-03.2). */
const FACTS: { key: keyof Pick<CrosslinkManager, "plans" | "kept" | "openSource" | "runsOn" | "syncs" | "codes" | "passkeys">; label: string }[] = [
  { key: "plans", label: "Plans" },
  { key: "kept", label: "Kept in" },
  { key: "openSource", label: "Open source" },
  { key: "runsOn", label: "Runs on" },
  { key: "syncs", label: "Syncs" },
  { key: "codes", label: "Two-factor codes" },
  { key: "passkeys", label: "Passkeys from another app" },
];

/**
 * Choose a manager (pw-prepare-manager, pw-prepare-manager-own): the three
 * side by side in a fixed order, and One I already use. Nothing is picked
 * for the user (PW-03, D-PW-008).
 */
export function Manager({
  offer,
  choice,
  action,
  onTyped,
  onUsed,
}: {
  offer: CrosslinkOffer;
  choice: CrosslinkChoice;
  action: Action;
  onTyped: (name: string | null) => void;
  onUsed: () => void;
}) {
  const [selected, setSelected] = useState<string | null>(choice.managerId ?? null);
  const [ownName, setOwnName] = useState(choice.ownManagerName ?? "");
  const typed = ownName.trim();
  const chosenName = selected === CROSSLINK_OWN ? typed || null : (offer.managers.find((m) => m.id === selected)?.name ?? null);
  const unchanged = selected === choice.managerId && (selected !== CROSSLINK_OWN || typed === choice.ownManagerName);

  const pick = (id: string) => {
    setSelected(id);
    onTyped(id === CROSSLINK_OWN && typed ? typed : null);
  };
  const use = () =>
    void action.run(async () => {
      await unwrap(commands.crosslinkPickManager(selected ?? "", selected === CROSSLINK_OWN ? typed : null));
      onTyped(null);
      onUsed();
    });

  return (
    <div className={styles.choose}>
      <div className={styles.titleRow}>
        <h2 className={styles.detailTitle}>Choose a manager</h2>
      </div>
      <StepHelp stepId="prepare.manager" title="About choosing a manager">
        These three are open source and import every browser's export. They are in a fixed order, not a ranking, and nothing is picked for you. Crosslink is not paid by any of them.
      </StepHelp>
      <div className={styles.list} role="radiogroup" aria-label="Password manager">
        {offer.managers.map((manager) => (
          <OptionCard key={manager.id} name="manager" value={manager.id} checked={selected === manager.id} title={manager.name} detail={manager.detail} onPick={pick}>
            <Facts facts={FACTS} row={manager} />
          </OptionCard>
        ))}
        <OptionCard name="manager" value={CROSSLINK_OWN} checked={selected === CROSSLINK_OWN} title="One I already use" detail="Type its name" onPick={pick}>
          {selected === CROSSLINK_OWN && (
            <span className={styles.own}>
              <TextField
                aria-label="Name of your manager"
                value={ownName}
                maxLength={CROSSLINK_OWN_NAME_MAX}
                onChange={(e) => {
                  setOwnName(e.target.value);
                  onTyped(e.target.value.trim() || null);
                }}
              />
              <span className={styles.ownNote}>
                Its guides are general ones, not written for {typed || "it"}. Look up its own export and import pages too.
              </span>
            </span>
          )}
        </OptionCard>
      </div>
      <p className={styles.snapshot}>{snapshotLine("manager list", offer.managers)} Check prices on each one's own site.</p>
      <div className={styles.useRow}>
        <Button variant="primary" disabled={!chosenName || unchanged || action.busy} onClick={use}>
          {chosenName ? `Use ${chosenName}` : "Pick one first"}
        </Button>
        <span>You can change this later. Sources already imported keep their status.</span>
      </div>
    </div>
  );
}
