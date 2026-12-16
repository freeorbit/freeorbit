import { SectionLabel } from "@freeorbit/ui-kit";

import styles from "./Facts.module.css";

/** A comparison card's facts, three to a row, as the provider list draws them (D-DS-049). */
export function Facts<T>({ facts, row }: { facts: { key: keyof T; label: string }[]; row: T }) {
  return (
    <dl className={styles.facts}>
      {facts.map((fact) => (
        <div key={String(fact.key)}>
          <SectionLabel as="dt" flush>
            {fact.label}
          </SectionLabel>
          <dd>{String(row[fact.key] ?? "")}</dd>
        </div>
      ))}
    </dl>
  );
}
