import type { ReactNode } from "react";

import type { FindRow } from "@freeorbit/plugin-client";
import { Button, Panel, Status, WindowedList } from "@freeorbit/ui-kit";

import { services } from "./guidesText.ts";
import styles from "./Guides.module.css";

// gm-guides-no-claude: says so, with Settings, and lists the services with no ticks (GM-35.7).
export function NoClaude({ help, rows }: { help: ReactNode; rows: FindRow[] }) {
  return (
    <section className={styles.tab}>
      {help}
      <Panel className={styles.panel}>
        <Status state="none">
          <span className={styles.strong}>Claude is not connected</span>
        </Status>
        <p className={styles.secondary}>
          Finding guides in bulk uses Claude and its web search. Connect Claude with your API key in Settings, under
          Assistant. Until then you can write a guide yourself on any service, or use Find a guide one at a time with
          the model you have.
        </p>
        <div className={styles.buttons}>
          <Button variant="primary" onClick={() => (window.location.hash = "#/settings")}>
            Open Settings
          </Button>
        </div>
      </Panel>
      <p className={styles.label}>{services(rows.length)} have no guide</p>
      <Panel className={styles.listPanel}>
        {/* Up to 600 services: only the rows in view are built (PERF-WINDOW). */}
        <WindowedList
          className={styles.scroll}
          items={rows}
          rowKey={(row) => row.organization}
          estimate={40}
          renderRow={(row) => (
            <div className={styles.row}>
              <span>
                <span className={styles.strong}>{row.name}</span> <span className={styles.muted}>{row.category}</span>
              </span>
              <span className={styles.why}>{row.labels.join(", ")}</span>
            </div>
          )}
        />
      </Panel>
    </section>
  );
}
