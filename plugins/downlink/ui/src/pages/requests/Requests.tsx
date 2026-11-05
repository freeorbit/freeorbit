import { useEffect, useState } from "react";

import { commands, errorText, openPart, type RequestRow, unwrap } from "@freeorbit/plugin-client";
import { ErrorLine, Icon, ListDetail, PartHeader, Select, Status } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { today } from "../today.ts";
import { takeOpening } from "./opening.ts";
import { companiesLine, groupRows, headerLine, rowKey } from "./rows.ts";
import { RequestPanel } from "./RequestPanel.tsx";
import styles from "./Requests.module.css";

// The dr-requests frames: every company and request on the left, grouped
// Follow up, Wait, and Ask, and the open one on the right (DR-06 to DR-11).
// Export arrives with chunk 32.
export function Requests() {
  const [rows, setRows] = useState<RequestRow[] | null>(null);
  const [open, setOpen] = useState<string | null>(null);
  const [collapsed, setCollapsed] = useState<string[]>([]);
  const [error, setError] = useState<string | null>(null);

  async function load(select?: string) {
    try {
      const next = await unwrap(commands.downlinkRequests(today()));
      setRows(next);
      setOpen((current) => select ?? current ?? (next[0] ? rowKey(next[0]) : null));
    } catch (err) {
      setError(errorText(err));
    }
  }

  useEffect(() => {
    // The overview may have opened this page on one company (MOD-062).
    const asked = takeOpening();
    void unwrap(commands.downlinkStartJourney())
      .then(() => load(asked ?? undefined))
      .catch((err) => setError(errorText(err)));
  }, []);

  const groups = groupRows(rows ?? []);
  const selected = groups.flatMap((group) => group.rows).find((item) => item.key === open) ?? null;

  return (
    <div className={styles.page}>
      <PartHeader plugin="Downlink" pluginHref={`#/plugins/${PLUGIN}`} title="Requests" lead={rows ? headerLine(rows, today()) : ""} />
      <ListDetail
        tight
        list={
          <div className={styles.list}>
            <div className={styles.listHead}>
              {/* "Closed" joins this filter with chunk 31 (DR-14). */}
              <Select label="Which requests" options={[{ value: "open", label: "All open" }]} value="open" onChange={() => undefined} />
              <span className={styles.muted}>{rows ? companiesLine(new Set(rows.map((row) => row.company.id)).size) : ""}</span>
            </div>
            {rows?.length === 0 && <p className={styles.empty}>No companies yet. Pick them in Prepare.</p>}
            {groups.map((group) => {
              const shut = collapsed.includes(group.id);
              return (
                <div key={group.id}>
                  <button
                    type="button"
                    className={styles.groupHead}
                    aria-expanded={!shut}
                    onClick={() => setCollapsed(shut ? collapsed.filter((id) => id !== group.id) : [...collapsed, group.id])}
                  >
                    <Icon name={shut ? "next" : "expanded"} size="small" />
                    <span>{group.label}</span>
                    <span className={styles.groupCount}>{group.rows.length}</span>
                  </button>
                  {!shut && (
                    <div className={styles.rowsBox} role="listbox" aria-label={group.label}>
                      {group.rows.map((item) => (
                        <button
                          key={item.key}
                          type="button"
                          role="option"
                          aria-selected={item.key === open}
                          className={item.key === open ? `${styles.listRow} ${styles.listRowOpen}` : styles.listRow}
                          onClick={() => setOpen(item.key)}
                        >
                          <span className={styles.grow}>
                            <span className={styles.rowTitle}>{item.row.company.name}</span>
                            <span className={styles.detail}>{item.detail}</span>
                          </span>
                          <Status state={item.state}>{item.status}</Status>
                        </button>
                      ))}
                    </div>
                  )}
                </div>
              );
            })}
            <button type="button" className={styles.link} onClick={() => openPart(PLUGIN, "prepare")}>
              <Icon name="add" />
              Add a company
            </button>
            <ErrorLine text={error} />
          </div>
        }
        detail={
          selected && (
            <RequestPanel
              key={selected.key}
              row={selected.row}
              onChanged={(request) => void load(request === undefined ? undefined : `request-${request}`)}
            />
          )
        }
      />
    </div>
  );
}
