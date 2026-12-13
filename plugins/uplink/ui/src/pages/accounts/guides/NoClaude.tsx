import { openSettings } from "@freeorbit/plugin-client";
import type { ReactNode } from "react";

import type { FindRow } from "@freeorbit/plugin-client";
import { Button, counted, Panel, Row, Status, WindowedRows } from "@freeorbit/ui-kit";

import text from "../accountsText.module.css";
import styles from "./Guides.module.css";

// gm-guides-no-claude: says so, with Settings, and lists the services with no ticks (GM-35.7).
export function NoClaude({ help, rows }: { help: ReactNode; rows: FindRow[] }) {
  return (
    <section className={styles.tab}>
      {help}
      <Panel className={styles.panel}>
        <Status state="none">
          <span className={text.strong}>Claude is not connected</span>
        </Status>
        <p className={text.secondary}>
          Finding guides in bulk uses Claude and its web search. Connect Claude with your API key in Settings, under
          Assistant. Until then you can write a guide yourself on any service, or use Find a guide one at a time with
          the model you have.
        </p>
        <div className={styles.buttons}>
          <Button variant="primary" onClick={() => openSettings("assistant")}>
            Open Settings
          </Button>
        </div>
      </Panel>
      {/* One frame, the count in its head strip (D-DS-146). Up to 600 services: only the rows in view are built (PERF-WINDOW). */}
      <WindowedRows
        className={styles.runList}
        bodyClassName={styles.scroll}
        head={`${counted(rows.length, "key service", "key services")} ${rows.length === 1 ? "has" : "have"} no guide`}
        items={rows}
        rowKey={(row) => row.organization}
        estimate={36}
        renderRow={(row) => (
          <Row trail={<span className={styles.why}>{row.labels.join(", ")}</span>}>
            <span className={text.strong}>{row.name}</span> <span className={text.muted}>{row.category}</span>
          </Row>
        )}
      />
    </section>
  );
}
