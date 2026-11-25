import { memo, useEffect, useMemo, useState } from "react";

import { commands, errorText, openPart, type RequestRow, unwrap } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, ListDetail, ListGroup, LoadFailed, PartHeader, Placeholder, Select, SelectableRow, Status } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { today } from "../../text/today.ts";
import { takeOpening } from "./opening.ts";
import { companiesLine, groupRows, headerLine, type ListFilter, type ListRow, rowKey } from "./rows.ts";
import { RequestPanel } from "./RequestPanel.tsx";
import styles from "./Requests.module.css";
import { useRequestsExport } from "./useRequestsExport.ts";

// The dr-requests frames: every company and request on the left, grouped
// Follow up, Wait, and Ask, or the closed ones (dr-requests-closed), and the
// open one on the right (DR-06 to DR-15), and Export in the toolbar (DR-16).
export function Requests() {
  const [rows, setRows] = useState<RequestRow[] | null>(null);
  const [open, setOpen] = useState<string | null>(null);
  const [filter, setFilter] = useState<ListFilter>("open");
  const [collapsed, setCollapsed] = useState<string[]>([]);
  // Export's error and a read's are two lines, so a read cannot wipe one and a good read clears the other (ERR-086).
  const [error, setError] = useState<string | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const { exporting, saved, exportAll } = useRequestsExport(setError);

  async function load(select?: string) {
    try {
      const next = await unwrap(commands.downlinkRequests(today()));
      setLoadError(null);
      setRows(next);
      setOpen((current) => select ?? current ?? (next[0] ? rowKey(next[0]) : null));
      // A request just closed, reopened, or asked again stays open, so the list follows it.
      const chosen = select ? next.find((row) => rowKey(row) === select) : undefined;
      if (chosen) setFilter(chosen.closed ? "closed" : "open");
    } catch (err) {
      setLoadError(errorText(err));
    }
  }

  useEffect(() => {
    // The overview may have opened this page on one company (MOD-062).
    const asked = takeOpening();
    void unwrap(commands.downlinkStartJourney())
      .then(() => load(asked ?? undefined))
      .catch((err) => setLoadError(errorText(err)));
  }, []);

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
            <Button size="small" disabled={exporting} onClick={() => void exportAll()}>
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
            loadError={loadError}
            onRetry={() => {
              setLoadError(null);
              void load();
            }}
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
  loadError,
  onRetry,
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
  loadError: string | null;
  onRetry: () => void;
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
      {/* Until the first read lands: loading, or the failed read with Try again (UI-033). */}
      {!rows && !loadError && <Placeholder state="loading">Loading your requests…</Placeholder>}
      {!rows && loadError && <LoadFailed title="Could not load your requests" error={loadError} onRetry={onRetry} />}
      {rows?.length === 0 && (
        <Placeholder state="empty" icon="company" title="No companies yet">
          Pick them in Prepare.
        </Placeholder>
      )}
      {rows && rows.length > 0 && groups.length === 0 && (
        <Placeholder
          state="empty"
          icon={filter === "closed" ? "request" : "done"}
          title={filter === "closed" ? "No closed requests yet" : "Every request is closed"}
        >
          {filter === "closed" ? "A request shows here once you close it." : "Switch to Closed to see them."}
        </Placeholder>
      )}
      {groups.length > 0 && (
        // One frame, a tinted head per status (D-DS-145). Only the rows in view
        // are built, so 1,200 requests cost a screenful, and the open one is
        // scrolled to (D-DS-138, PERF-WINDOW, PERF-079).
        <ListGroup
          className={styles.groups}
          role="listbox"
          aria-label="Requests"
          indent
          collapsed={new Set(collapsed)}
          onToggleGroup={(id) => onCollapsed(collapsed.includes(id) ? collapsed.filter((was) => was !== id) : [...collapsed, id])}
          groups={groups.map((group) => ({ id: group.id, label: group.label, count: group.rows.length, items: group.rows }))}
          rowKey={(item) => item.key}
          estimate={52}
          reveal={open ?? undefined}
          renderRow={(item) => <RequestItem item={item} selected={item.key === open} onOpen={onOpen} />}
        />
      )}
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
      <ErrorLine text={rows ? loadError : null} />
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
