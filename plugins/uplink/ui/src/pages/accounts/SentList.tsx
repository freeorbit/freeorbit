import { Fragment, useState, type Key, type ReactNode } from "react";

import { Button, Row, Rows, SectionLabel, WindowedRows } from "@freeorbit/ui-kit";

import text from "./accountsText.module.css";
import styles from "./SentList.module.css";

// What a Claude run sends, for each service, before it is sent: Fetch guides'
// and Suggest categories' confirmations (GM-37.1, GM-42.3). The first two
// rows, then "and N more" with Show all. One framed list (D-DS-140); up to
// 600 once shown all, in a capped box that builds only the rows in view
// (D-DS-139, PERF-WINDOW).
export function SentList<T>({
  items,
  rowKey,
  name,
  sent,
  never,
}: {
  items: T[];
  rowKey: (item: T) => Key;
  /** The service's name, first on its row. */
  name: (item: T) => string;
  /** What is sent for it, after its name. */
  sent: (item: T) => string;
  /** What is never sent, under the list. */
  never: ReactNode;
}) {
  const [all, setAll] = useState(false);
  const shown = all ? items : items.slice(0, 2);
  const row = (item: T) => (
    <Row compact className={styles.sentRow}>
      <span className={text.strong}>{name(item)}</span>
      <span className={text.secondary}>{sent(item)}</span>
    </Row>
  );
  return (
    <>
      <SectionLabel className={text.label}>What is sent, for each service</SectionLabel>
      {all ? (
        <WindowedRows
          className={`${styles.sentRows} ${styles.sentList}`}
          items={shown}
          rowKey={rowKey}
          estimate={28}
          renderRow={row}
        />
      ) : (
        <Rows className={styles.sentRows}>
          {shown.map((item) => (
            <Fragment key={rowKey(item)}>{row(item)}</Fragment>
          ))}
          {items.length > 2 && (
            <Row compact className={styles.sentRow}>
              <span className={text.strong}>and {items.length - 2} more</span>
              <Button variant="text" size="small" onClick={() => setAll(true)}>
                Show all {items.length}
              </Button>
            </Row>
          )}
        </Rows>
      )}
      <p className={text.muted}>{never}</p>
    </>
  );
}

