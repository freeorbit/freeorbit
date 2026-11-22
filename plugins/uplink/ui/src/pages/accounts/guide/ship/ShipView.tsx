import { useEffect, useState } from "react";

import { unwrap, useAction } from "@freeorbit/plugin-client";
import { commands, type ShipList } from "@freeorbit/plugin-client/dev-bindings";
import { Button, ErrorLine, LoadFailed, Panel, Pill } from "@freeorbit/ui-kit";

import { chooseRepo, ChooseRepoPrompt } from "./ChooseRepo.tsx";
import { ShipMany } from "./ShipMany.tsx";
import { ShipRows } from "./ShipRows.tsx";
import { firstTicks, matchingCount, shownRows } from "./shipList.ts";
import styles from "./Ship.module.css";

// gm-guides-shiplist. The Shipping list under Guides, in a developer build
// only (GM-41.14 to GM-41.22, D-GM-156): each service whose file in the
// repository copy would change, ticked and added at once. Loaded only behind
// __DEV_CATALOG__ (D-GM-136).
export default function ShipView({ onCount }: { onCount: (count: number) => void }) {
  const [list, setList] = useState<ShipList | null>(null);
  const [ticked, setTicked] = useState<Set<string>>(new Set());
  const [showMatching, setShowMatching] = useState(false);
  const [adding, setAdding] = useState(false);
  const { busy, error, run } = useAction();
  const loaded = (next: ShipList) => {
    setList(next);
    setTicked(firstTicks(next.rows));
    onCount(shownRows(next.rows, false).length);
  };
  const load = () => void run(async () => loaded(await unwrap(commands.uplinkShipList())));
  useEffect(load, []);
  const onChoose = () => void run(() => chooseRepo(async (path) => loaded(await unwrap(commands.uplinkShipListChooseRepo(path)))));
  const onTick = (organizations: string[], on: boolean) =>
    setTicked((was) => {
      const next = new Set(was);
      for (const org of organizations) {
        if (on) next.add(org);
        else next.delete(org);
      }
      return next;
    });

  if (!list) {
    if (!error) return null;
    return <LoadFailed title="Could not load the shipping list" error={error} onRetry={load} />;
  }
  if (!list.repo) {
    return (
      <Panel>
        <ChooseRepoPrompt why="Its service files are compared with your checked guides." busy={busy} onChoose={onChoose} />
        <ErrorLine text={error} />
      </Panel>
    );
  }
  const picked = list.rows.filter((row) => ticked.has(row.organization) && row.preview);
  return (
    <>
      <p className={styles.shipIntro}>
        <Pill tone="accent">Developer build</Pill>
        <span className={styles.secondary}>Checked found guides, and your own from the side panel, that would change your copy at {list.repo}.</span>
      </p>
      <Panel className={styles.shipList}>
        <ShipRows
          rows={shownRows(list.rows, showMatching)}
          matching={matchingCount(list.rows)}
          showMatching={showMatching}
          ticked={ticked}
          onTick={onTick}
          onShowMatching={setShowMatching}
        />
        <div className={styles.shipFoot}>
          <span className={styles.strong}>{picked.length} ticked</span>
          <span className={styles.secondary}>Nothing is committed.</span>
          <Button size="small" onClick={onChoose} disabled={busy}>
            Change folder
          </Button>
          <Button variant="primary" className={styles.push} disabled={busy || picked.length === 0} onClick={() => setAdding(true)}>
            Add {picked.length} to shipped catalog
          </Button>
        </div>
      </Panel>
      <ErrorLine text={error} />
      {adding && (
        <ShipMany
          repo={list.repo}
          rows={picked}
          onClose={(wrote) => {
            setAdding(false);
            if (wrote) load();
          }}
        />
      )}
    </>
  );
}
