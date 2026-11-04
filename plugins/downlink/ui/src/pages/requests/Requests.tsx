import { useEffect, useState } from "react";

import { commands, errorText, openPart, type RequestRow, unwrap } from "@freeorbit/plugin-client";
import { ErrorLine, Icon, ListDetail, PartHeader, SectionLabel, SelectableRow, Status } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { companiesLine, groupRows, headerLine, rowKey } from "./rows.ts";
import { RequestPanel } from "./RequestPanel.tsx";
import styles from "./Requests.module.css";

// dr-requests-ask, dr-requests-letter, dr-requests-send, and their variants:
// every company and request on the left, the open one on the right (DR-06 to
// DR-08). Follow up arrives with chunk 31, and Export with chunk 32.
export function Requests() {
  const [rows, setRows] = useState<RequestRow[] | null>(null);
  const [open, setOpen] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function load(select?: string) {
    try {
      const next = await unwrap(commands.downlinkRequests());
      setRows(next);
      setOpen((current) => select ?? current ?? (next[0] ? rowKey(next[0]) : null));
    } catch (err) {
      setError(errorText(err));
    }
  }

  useEffect(() => {
    void unwrap(commands.downlinkStartJourney())
      .then(() => load())
      .catch((err) => setError(errorText(err)));
  }, []);

  const groups = groupRows(rows ?? []);
  const selected = groups.flatMap((group) => group.rows).find((item) => item.key === open) ?? null;

  return (
    <div>
      <PartHeader plugin="Downlink" pluginHref={`#/plugins/${PLUGIN}`} title="Requests" lead={rows ? headerLine(rows) : ""} />
      <ListDetail
        list={
          <div className={styles.list}>
            <div className={styles.listHead}>
              <span>All open</span>
              <span className={styles.muted}>{rows ? companiesLine(new Set(rows.map((row) => row.company.id)).size) : ""}</span>
            </div>
            {rows?.length === 0 && <p className={styles.empty}>No companies yet. Pick them in Prepare.</p>}
            {groups.map((group) => (
              <div key={group.id} role="listbox" aria-label={group.label}>
                <SectionLabel>
                  {group.label} <span className={styles.muted}>{group.rows.length}</span>
                </SectionLabel>
                {group.rows.map((item) => (
                  <SelectableRow
                    key={item.key}
                    flat
                    title={item.row.company.name}
                    detail={item.detail}
                    trailing={<Status state={item.state}>{item.status}</Status>}
                    selected={item.key === open}
                    onSelect={() => setOpen(item.key)}
                  />
                ))}
              </div>
            ))}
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
