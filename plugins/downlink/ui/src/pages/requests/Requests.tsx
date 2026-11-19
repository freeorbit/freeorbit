import { memo, useEffect, useMemo, useState } from "react";

import { commands, errorText, openPart, type RequestRow, unwrap } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, ListDetail, ListGroup, PartHeader, Select, SelectableRow, Status } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { exportRequests } from "../../parts/exportRequests.ts";
import { today } from "../../text/today.ts";
import { takeOpening } from "./opening.ts";
import { companiesLine, groupRows, headerLine, type ListFilter, type ListRow, rowKey } from "./rows.ts";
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

  // Grouped once per read or filter, not on every render (PERF-014).
  const groups = useMemo(() => groupRows(rows ?? [], filter), [rows, filter]);
  const selected = useMemo(
    () => groups.flatMap((group) => group.rows).find((item) => item.key === open) ?? null,
    [groups, open],
  );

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
        pane={{ id: "downlink.requests", label: "Resize the company list" }}
        list={
          <RequestList
            rows={rows}
            groups={groups}
            filter={filter}
            open={open}
            collapsed={collapsed}
            saved={saved}
            error={error}
            onFilter={(value) => {
              setFilter(value);
              const first = groupRows(rows ?? [], value)[0]?.rows[0];
              setOpen(first ? first.key : null);
            }}
            onOpen={setOpen}
            onCollapsed={setCollapsed}
          />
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

/** The list beside the open request: the filter, each group of requests, Add a company, and what was saved (MOD-104). */
function RequestList({
  rows,
  groups,
  filter,
  open,
  collapsed,
  saved,
  error,
  onFilter,
  onOpen,
  onCollapsed,
}: {
  rows: RequestRow[] | null;
  groups: ReturnType<typeof groupRows>;
  filter: ListFilter;
  open: string | null;
  collapsed: string[];
  saved: string | null;
  error: string | null;
  onFilter: (filter: ListFilter) => void;
  onOpen: (key: string) => void;
  onCollapsed: (groups: string[]) => void;
}) {
  return (
    <div className={styles.list}>
      <div className={styles.listHead}>
        <Select
          label="Which requests"
          options={[
            { value: "open", label: "All open" },
            { value: "closed", label: "Closed" },
          ]}
          value={filter}
          onChange={(value) => onFilter(value as ListFilter)}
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
          <ListGroup
            key={group.id}
            label={group.label}
            count={group.rows.length}
            collapsed={shut}
            onToggle={() => onCollapsed(shut ? collapsed.filter((id) => id !== group.id) : [...collapsed, group.id])}
          >
            {group.rows.map((item) => (
              <RequestItem key={item.key} item={item} selected={item.key === open} onOpen={onOpen} />
            ))}
          </ListGroup>
        );
      })}
      <Button variant="text" size="small" onClick={() => openPart(PLUGIN, "prepare")}>
        <Icon name="add" />
        Add a company
      </Button>
      {saved && (
        <p className={styles.note} role="status">
          {saved}
        </p>
      )}
      <ErrorLine text={error} />
    </div>
  );
}

/**
 * One company's row. Opening another request redraws only the two rows whose
 * selection changed, not all of them (PERF-014). `onOpen` is a state setter,
 * so it keeps its identity.
 */
const RequestItem = memo(function RequestItem({
  item,
  selected,
  onOpen,
}: {
  item: ListRow;
  selected: boolean;
  onOpen: (key: string) => void;
}) {
  return (
    <SelectableRow
      flat
      title={item.row.company.name}
      detail={item.detail}
      trailing={<Status state={item.state}>{item.status}</Status>}
      selected={selected}
      onSelect={() => onOpen(item.key)}
    />
  );
});
