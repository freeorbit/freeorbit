import { useState } from "react";

import { Button, ConfirmDialog, ErrorLine, Row, Rows, TextField, WindowedRows } from "@freeorbit/ui-kit";

import { capCents, dollars, guides, roundDollars, ticked, type CapRange, type PickRow } from "./guidesText.ts";
import styles from "./Guides.module.css";

// gm-guides-confirm. What is sent for each service, the estimate, and the cap
// for this run (GM-37.1, GM-37.2). It is the run's Ask each time prompt: one
// yes covers this run's services (D-GM-119). A check is asked the same way,
// with its own words (GM-39.3).
export function FetchDialog({
  kind = "find",
  rows,
  capCents: startCap,
  capRange,
  busy,
  error,
  onFetch,
  onCancel,
}: {
  kind?: "find" | "check";
  rows: PickRow[];
  capCents: number;
  capRange: CapRange;
  busy: boolean;
  error: string | null;
  onFetch: (capCents: number) => void;
  onCancel: () => void;
}) {
  const [cap, setCap] = useState(dollars(startCap));
  const [all, setAll] = useState(false);
  const [tried, setTried] = useState(false);
  const picked = rows.filter((row) => row.ticked && row.held === null);
  const total = ticked(rows);
  const cents = capCents(cap, capRange);
  const outOfRange = `The cap takes ${roundDollars(capRange.min)} to ${roundDollars(capRange.max)}.`;
  const shown = all ? picked : picked.slice(0, 2);
  const check = kind === "check";
  const fetchLabel = `${check ? "Check" : "Fetch"} ${guides(total.guides)}`;
  const title = check
    ? `Check ${guides(total.guides)} for newer steps?`
    : total.count === 1
      ? "Fetch a guide for 1 service?"
      : `Fetch guides for ${total.count} services?`;

  return (
    <ConfirmDialog
      title={title}
      tone="primary"
      busy={busy}
      confirmLabel={fetchLabel}
      onConfirm={() => {
        setTried(true);
        if (cents !== null) onFetch(cents);
      }}
      onCancel={onCancel}
    >
      <p className={styles.secondary}>
        {check
          ? "Claude, Sonnet, will read the service's pages again and compare them with the steps you have now. A guide that still matches gets a new checked date; one whose steps changed arrives as a found guide, marked Not checked."
          : "Claude, Sonnet, will search the web and read the pages it picks, and may search with words from what is sent. Pages can be wrong, so each guide arrives marked Not checked."}
      </p>
      <p className={styles.label}>What is sent, for each service</p>
      {/* One framed list (D-DS-140). Up to 600 once shown all: a capped box that builds only the rows in view (D-DS-139, PERF-WINDOW). */}
      {all ? (
        <WindowedRows
          className={`${styles.sentRows} ${styles.sentList}`}
          items={shown}
          rowKey={(row) => row.organization}
          estimate={28}
          renderRow={(row) => <SentRow row={row} />}
        />
      ) : (
        <Rows className={styles.sentRows}>
          {shown.map((row) => (
            <SentRow key={row.organization} row={row} />
          ))}
          {picked.length > 2 && (
            <Row compact className={styles.sentRow}>
              <span className={styles.strong}>and {picked.length - 2} more</span>
              <Button variant="text" size="small" onClick={() => setAll(true)}>
                Show all {picked.length}
              </Button>
            </Row>
          )}
        </Rows>
      )}
      <p className={styles.muted}>
        {check
          ? "Also sent: the current steps of each guide, and whether it is old or flagged. Never sent: your mail, a flag's reason, your own guides, or any address."
          : "Never sent: your mail, subjects, message counts, or any address."}
      </p>
      <div className={styles.capRow}>
        <span className={styles.field}>
          <span className={styles.secondary}>Estimate</span>
          <span className={styles.strong}>about {dollars(total.cents)}</span>
        </span>
        <span className={styles.field}>
          <span className={styles.secondary}>Stop at</span>
          <TextField aria-label="Stop at" value={cap} onChange={(event) => setCap(event.target.value)} />
        </span>
      </div>
      <ErrorLine text={tried && cents === null ? outOfRange : error} />
      <p className={styles.muted}>
        No new service starts once the next one could pass the cap, and one already started stops at its share of it,
        so a run stays within the cap, or passes it by a few cents at most for what Claude reads in its last step.
        Billed to your Claude account.
      </p>
    </ConfirmDialog>
  );
}

/** One service as it is sent: its name, then its domain, category and tasks. */
function SentRow({ row }: { row: PickRow }) {
  return (
    <Row compact className={styles.sentRow}>
      <span className={styles.strong}>{row.name}</span>
      <span className={styles.secondary}>
        {row.organization} · {row.category} · {row.taskNames.join(", ")}
      </span>
    </Row>
  );
}
