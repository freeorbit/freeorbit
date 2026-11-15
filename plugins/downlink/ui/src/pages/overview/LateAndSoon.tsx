import type { RequestRow } from "@freeorbit/plugin-client";
import { Button, Rows, SectionLabel, Status } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { dayMonth, shortDate } from "../../text/dates.ts";
import { openRequests } from "../requests/opening.ts";
import { inDaysLine, lateLine } from "../requests/wait/progressLines.ts";
import { rowKey } from "../requests/rows.ts";
import { soonShown } from "./overviewParts.ts";
import styles from "./Overview.module.css";

/** "Late and due soon" above the blocks: the late requests, those due within a week, then the checks due, with Open; past five, a line opens Requests (DR-01, DR-15, Q-115). */
export function LateAndSoon({ rows, today }: { rows: RequestRow[]; today: string }) {
  if (rows.length === 0) return null;
  const { shown, rest } = soonShown(rows);
  return (
    <section className={styles.soon} aria-label="Late and due soon">
      <div className={styles.soonHead}>
        <SectionLabel>Late and due soon</SectionLabel>
        <span className={styles.muted}>Today, {shortDate(today)}</span>
      </div>
      <Rows className={styles.soonRows}>
        {shown.map((row) => (
          <div key={row.request} className={styles.soonRow}>
            <span className={styles.soonWhen}>
              {row.closed ? (
                <Status state="progress">Check due</Status>
              ) : (
                <Status state={row.lateDays ? "waiting" : "progress"}>
                  {row.lateDays ? lateLine(row.lateDays) : inDaysLine(row.due ?? today, today)}
                </Status>
              )}
            </span>
            <span className={styles.soonWhat}>
              <span className={styles.soonName}>{row.company.name}</span>{" "}
              <span className={styles.secondary}>
                {row.closed
                  ? `· ask again what it still holds · from `
                  : `· ${row.asked.join(", ").toLowerCase()} · ${row.lateDays ? "was due" : "due"} `}
                <span className={styles.nowrap}>{dayMonth((row.closed ? row.checkOn : row.due) ?? today)}</span>
              </span>
            </span>
            <Button variant="text" size="small" onClick={() => openRequests(PLUGIN, rowKey(row))}>
              Open
            </Button>
          </div>
        ))}
      </Rows>
      {rest && (
        <Button variant="text" size="small" onClick={() => openRequests(PLUGIN)}>
          {rest}
        </Button>
      )}
    </section>
  );
}
