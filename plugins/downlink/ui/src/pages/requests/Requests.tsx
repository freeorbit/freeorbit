import { useEffect, useState } from "react";

import { commands, errorText, openPart, type RequestRow, unwrap } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, ListDetail, PartHeader, Rows, Select, Status } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { exportRequests } from "../records/exportRequests.ts";
import { today } from "../today.ts";
import { takeOpening } from "./opening.ts";
import { companiesLine, groupRows, headerLine, type ListFilter, rowKey } from "./rows.ts";
import { RequestPanel } from "./RequestPanel.tsx";
import styles from "./Requests.module.css";

// The dr-requests frames: every company and request on the left, grouped
// Follow up, Wait, and Ask, or the closed ones (dr-requests-closed), and the
// open one on the right (DR-06 to DR-15), and Export in the toolbar (DR-16).
export function Requests() {
  const [rows, setRows] = useState<RequestRow[] | null>(null);
  const [open, setOpen] = useState<string | null>(null);
  const [filter, setFilter] = useState<ListFilter>("open");
  const [collapsed, setCollapsed] = useState<string[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [exporting, setExporting] = useState(false);
  const [saved, setSaved] = useState<string | null>(null);

  async function load(select?: string) {
    try {
      const next = await unwrap(commands.downlinkRequests(today()));
      setRows(next);
      setOpen((current) => select ?? current ?? (next[0] ? rowKey(next[0]) : null));
      // A request just closed, reopened, or asked again stays open, so the list follows it.
      const chosen = select ? next.find((row) => rowKey(row) === select) : undefined;
      if (chosen) setFilter(chosen.closed ? "closed" : "open");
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

  async function exportAll() {
    setError(null);
    setSaved(null);
    setExporting(true);
    try {
      // Say where it went, as a person expects after saving (E2E-001).
      const name = await exportRequests(null, "Downlink requests");
      if (name) setSaved(`Saved ${name}.`);
    } catch (err) {
      setError(errorText(err));
    } finally {
      setExporting(false);
    }
  }

  const groups = groupRows(rows ?? [], filter);
  const selected = groups.flatMap((group) => group.rows).find((item) => item.key === open) ?? null;

  return (
    <div className={styles.page}>
      <PartHeader plugin="Downlink" pluginHref={`#/plugins/${PLUGIN}`} title="Requests"
        lead={rows ? headerLine(rows, today()) : ""}
        actions={
          rows?.some((row) => row.request != null) && (
            <Button disabled={exporting} onClick={() => void exportAll()}>
              <Icon name="export" />
              Export
            </Button>
          )
        }
      />
      <ListDetail
        tight
        list={
          <div className={styles.list}>
            <div className={styles.listHead}>
              <Select
                label="Which requests"
                options={[
                  { value: "open", label: "All open" },
                  { value: "closed", label: "Closed" },
                ]}
                value={filter}
                onChange={(value) => {
                  setFilter(value as ListFilter);
                  const first = groupRows(rows ?? [], value as ListFilter)[0]?.rows[0];
                  setOpen(first ? first.key : null);
                }}
              />
              <span className={styles.muted}>{rows ? companiesLine(new Set(rows.map((row) => row.company.id)).size) : ""}</span>
            </div>
            {rows?.length === 0 && <p className={styles.empty}>No companies yet. Pick them in Prepare.</p>}
            {rows && rows.length > 0 && groups.length === 0 && (
              <p className={styles.empty}>{filter === "closed" ? "No closed requests yet." : "Every request is closed."}</p>
            )}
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
                    <Rows className={styles.rowsBox} role="listbox" aria-label={group.label}>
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
                    </Rows>
                  )}
                </div>
              );
            })}
            <button type="button" className={styles.link} onClick={() => openPart(PLUGIN, "prepare")}>
              <Icon name="add" />
              Add a company
            </button>
            {saved && (
              <p className={styles.note} role="status">
                {saved}
              </p>
            )}
            <ErrorLine text={error} />
          </div>
        }
        detail={
          selected && (
            <RequestPanel
              key={selected.key}
              row={selected.row}
              onChanged={(request) => void load(request === undefined ? undefined : `request-${request}`)}
              onRemoved={() => {
                setOpen(null);
                void load();
              }}
            />
          )
        }
      />
    </div>
  );
}
