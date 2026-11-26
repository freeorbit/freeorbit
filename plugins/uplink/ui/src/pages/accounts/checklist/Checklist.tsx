import { memo, type ReactNode, useCallback, useLayoutEffect, useRef, useState } from "react";

import type { CategoryOption, FoundService, ServiceAdded, ListOrder } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, Icon, ListDetail, ListGroup, Placeholder, SearchField, SelectableRow, SuggestedMark, TextField, Tooltip, useScrollFade } from "@freeorbit/ui-kit";

import { rowLine } from "../../../text/format.ts";
import { sameRow } from "../../../parts/sameRow.ts";
import { Arrows, FilterMenu, Progress, STATUS_COUNTS } from "./ChecklistControls.tsx";
import { type ServiceGroup } from "./checklistRows.ts";
import { type Mark, rowMarks } from "./rowMarks.ts";
import { SuggestedStrip } from "./SuggestedStrip.tsx";
import { useChecklistView } from "./useChecklistView.ts";
import { OpenService } from "../OpenService.tsx";
import styles from "./Checklist.module.css";
import { counted } from "@freeorbit/ui-kit/format";

/** The checklist tab's list and the open service beside it, with filters, reorder mode, and adding or removing a service. */
export function Checklist({
  rows,
  order,
  categories,
  busy,
  onCategory,
  onStatus,
  onSplit,
  onConfirm,
  onMove,
  onMoveGroup,
  onReset,
  onAdd,
  onRemove,
  onGuideChanged,
  progressNote,
}: {
  rows: FoundService[];
  order: ListOrder;
  categories: CategoryOption[];
  busy: boolean;
  onCategory: (organization: string, categoryId: string) => void;
  onStatus: (organization: string, statusId: string) => void;
  /** Split a row of one company back into its parts (GM-43.4). */
  onSplit: (organization: string) => void;
  /** Confirm one suggestion, or with none named every one still marked (GM-42.11, GM-42.12). */
  onConfirm: (organization?: string) => void;
  onMove: (organization: string, direction: "earlier" | "later") => void;
  onMoveGroup: (categoryId: string, direction: "earlier" | "later") => void;
  onReset: () => void;
  onAdd: (name: string) => Promise<ServiceAdded | null>;
  onRemove: (organization: string) => Promise<boolean>;
  onGuideChanged: () => void;
  progressNote?: ReactNode;
}) {
  const view = useChecklistView(rows, order, categories);
  const { statusFilter, removing, setRemoving, selected, next, open } = view;
  const move = useStable(onMove);
  const moveGroup = useStable(onMoveGroup);
  const listFade = useScrollFade<HTMLDivElement>();

  return (
    <>
      <Progress rows={rows} active={statusFilter} note={progressNote} />
      {view.suggestedCount > 0 && (
        <SuggestedStrip
          count={view.suggestedCount}
          showing={view.suggestedOnly}
          busy={busy}
          onShow={view.setOnlySuggested}
          onConfirmAll={() => onConfirm()}
        />
      )}
      <ListDetail
        tight
        pane={{ id: "uplink.checklist", label: "Resize the service list" }}
        list={
          <ServiceList
            view={view}
            listFade={listFade}
            order={order}
            busy={busy}
            onMove={move}
            onMoveGroup={moveGroup}
            onReset={onReset}
            onAdd={onAdd}
          />
        }
        detail={
          selected && (
            <OpenService
              key={selected.organization}
              row={selected}
              categories={categories}
              busy={busy}
              next={next}
              onCategory={onCategory}
              onStatus={onStatus}
              onSplit={onSplit}
              onConfirm={onConfirm}
              onNext={() => next && open(next)}
              onRemove={() => setRemoving(selected)}
              onGuideChanged={onGuideChanged}
            />
          )
        }
      />
      {removing && (
        <RemoveServiceDialog
          row={removing}
          busy={busy}
          onConfirm={() => {
            void onRemove(removing.organization).then((gone) => {
              if (gone) setRemoving(null);
            });
          }}
          onCancel={() => setRemoving(null)}
        />
      )}
    </>
  );
}

/** A function that keeps its identity while always calling the latest one given, for memoized rows (PERF-011). */
function useStable<A extends unknown[]>(fn: (...args: A) => void): (...args: A) => void {
  const latest = useRef(fn);
  useLayoutEffect(() => {
    latest.current = fn;
  });
  return useCallback((...args: A) => latest.current(...args), []);
}

/** The list panel: the toolbar, what an empty list says, the groups of services, and the add link. */
function ServiceList({
  view,
  listFade,
  order,
  busy,
  onMove,
  onMoveGroup,
  onReset,
  onAdd,
}: {
  view: ReturnType<typeof useChecklistView>;
  listFade: (node: HTMLDivElement | null) => void;
  order: ListOrder;
  busy: boolean;
  onMove: (organization: string, direction: "earlier" | "later") => void;
  onMoveGroup: (categoryId: string, direction: "earlier" | "later") => void;
  onReset: () => void;
  onAdd: (name: string) => Promise<ServiceAdded | null>;
}) {
  const {
    reordering,
    setReordering,
    category,
    setCategoryFilter,
    statusFilter,
    setStatusFilter,
    search,
    setSearch,
    hiddenMatches,
    searchAll,
    collapsed,
    usedCategories,
    shown,
    groups,
    lead,
    selected,
    setSelectedId,
    toggle,
    showAdded,
  } = view;
  return (
    <div
      className={shown.length === 0 ? `${styles.listPanel} ${styles.listEmpty}` : styles.listPanel}
      // The fade's ref is stable, so its observers are set up once (PERF-069).
      ref={listFade}
    >
      <ChecklistToolbar
        order={order}
        reordering={reordering}
        busy={busy}
        category={category}
        categories={usedCategories}
        status={statusFilter}
        search={search}
        onSearch={setSearch}
        onCategory={setCategoryFilter}
        onStatus={setStatusFilter}
        onReordering={setReordering}
        onReset={onReset}
      />
      {shown.length === 0 && <EmptyNote search={search} hiddenMatches={hiddenMatches} onSearchAll={searchAll} />}
      {shown.length > 0 && (
        <ServiceGroups
          groups={groups}
          leadId={lead?.id}
          reordering={reordering}
          showStatus={statusFilter !== "todo"}
          collapsed={collapsed}
          selected={selected?.organization}
          busy={busy}
          onToggle={toggle}
          onSelect={setSelectedId}
          onMove={onMove}
          onMoveGroup={onMoveGroup}
        />
      )}
      <AddService hidden={reordering} busy={busy} onAdd={onAdd} onAdded={showAdded} />
    </div>
  );
}

/** Removing a service the user added: what goes, and what does not (GM-14). */
function RemoveServiceDialog({ row, busy, onConfirm, onCancel }: { row: FoundService; busy: boolean; onConfirm: () => void; onCancel: () => void }) {
  return (
    <ConfirmDialog title={`Remove ${row.name}?`} confirmLabel="Remove" cancelLabel="Keep it" busy={busy} onConfirm={onConfirm} onCancel={onCancel}>
      <p className={styles.dialogLead}>
        {row.name} comes off your checklist. Its status, and any guide you wrote for it, are deleted from this computer.
      </p>
      <p className={styles.dialogNote}>This does not contact {row.name} or change your account there.</p>
    </ConfirmDialog>
  );
}

/** What an empty list says: the filter or search found nothing, and how many the filters hide (D-GM-147). */
function EmptyNote({ search, hiddenMatches, onSearchAll }: { search: string; hiddenMatches: number; onSearchAll: () => void }) {
  const query = search.trim();
  if (query === "") {
    return (
      <Placeholder state="empty" icon="search" title="No services match this filter">
        Choose another status or category.
      </Placeholder>
    );
  }
  const title = `No services match "${query}"`;
  if (hiddenMatches === 0) {
    return (
      <Placeholder state="empty" icon="search" title={title}>
        Search for another name or domain.
      </Placeholder>
    );
  }
  return (
    <Placeholder
      state="empty"
      icon="search"
      title={title}
      action={
        <Button variant="text" size="small" onClick={onSearchAll}>
          Search all services
        </Button>
      }
    >
      {counted(hiddenMatches, "more matches", "more match")} in other statuses or categories.
    </Placeholder>
  );
}

/** The bar over the list: the search, filters, and order, or the order and Done in reorder mode. */
function ChecklistToolbar({
  order,
  reordering,
  busy,
  category,
  categories,
  status,
  search,
  onSearch,
  onCategory,
  onStatus,
  onReordering,
  onReset,
}: {
  order: ListOrder;
  reordering: boolean;
  busy: boolean;
  category: string;
  categories: CategoryOption[];
  status: string;
  search: string;
  onSearch: (search: string) => void;
  onCategory: (id: string) => void;
  onStatus: (id: string) => void;
  onReordering: (reordering: boolean) => void;
  onReset: () => void;
}) {
  const orderLabel = order === "suggested" ? "Suggested order" : "Your order";
  if (reordering) {
    return (
      <>
        <div className={styles.listBar}>
          <span className={styles.orderStrong}>{orderLabel}</span>
          <span className={styles.barActions}>
            {order === "yours" && (
              <Button variant="text" size="small" onClick={onReset} disabled={busy}>
                Use the suggested order
              </Button>
            )}
            <Button size="small" onClick={() => onReordering(false)}>
              Done
            </Button>
          </span>
        </div>
        <p className={styles.reorderNote}>Move a service, or a whole group.</p>
      </>
    );
  }
  return (
    <div className={styles.toolbar}>
      {/* Always shown above the filters, matching names and domains (D-GM-145, D-GM-147). */}
      <SearchField value={search} onChange={onSearch} label="Search by name or domain" />
      <div className={styles.filters}>
        <FilterMenu
          label="Category"
          value={category}
          options={[{ id: "all", label: "All categories" }, ...categories]}
          onChange={onCategory}
        />
        <FilterMenu
          label="Status"
          value={status}
          options={[{ id: "all", label: "All statuses" }, ...STATUS_COUNTS]}
          onChange={onStatus}
        />
        {/* The arrows icon on the filter row, as gm-accounts draws it (D-GM-109). */}
        {/* The theme's tooltip, not the system's title tip (UI-039, MOD-282). */}
        {/* The wrapper is the row's item, so it keeps the button at the row's end. */}
        <span className={styles.reorder}>
          <Tooltip text={`Reorder (${orderLabel.toLowerCase()})`} place="below">
            <Button size="square" aria-label={`Reorder, ${orderLabel.toLowerCase()}`} onClick={() => onReordering(true)}>
              <Icon name="reorder" size="small" />
            </Button>
          </Tooltip>
        </span>
      </div>
    </div>
  );
}

/**
 * The services in one frame, a tinted head for each group (D-DS-145): a
 * chevron that closes it, or arrows on the heads and rows in reorder mode.
 * Heads and rows are one windowed list, so only those in view are built
 * (D-DS-138, PERF-079); each row is memoized (PERF-011).
 */
function ServiceGroups({
  groups,
  leadId,
  reordering,
  showStatus,
  collapsed,
  selected,
  busy,
  onToggle,
  onSelect,
  onMove,
  onMoveGroup,
}: {
  groups: ServiceGroup[];
  leadId: string | undefined;
  reordering: boolean;
  /** Under the To do filter every row is to do, so it says nothing (D-DS-152). */
  showStatus: boolean;
  collapsed: ReadonlySet<string>;
  selected: string | undefined;
  busy: boolean;
  onToggle: (groupId: string) => void;
  onSelect: (organization: string) => void;
  onMove: (organization: string, direction: "earlier" | "later") => void;
  onMoveGroup: (categoryId: string, direction: "earlier" | "later") => void;
}) {
  return (
    <ListGroup
      className={styles.groups}
      role="listbox"
      aria-label="Services"
      indent={!reordering}
      collapsed={reordering ? undefined : collapsed}
      onToggleGroup={reordering ? undefined : onToggle}
      estimate={52}
      reveal={selected}
      rowKey={(entry) => entry.row.organization}
      groups={groups.map((group, position) => {
        // One mark for both heads, so the reorder head shows the lightbulb too (MOD-328).
        const mark =
          group.id === leadId ? (
            <span className={styles.lead}>
              <span aria-hidden="true">·</span>
              <SuggestedMark>Suggested first</SuggestedMark>
            </span>
          ) : undefined;
        return {
          id: group.id,
          label: group.label,
          mark,
          count: group.rows.length,
          head: reordering ? (
            <>
              <span className={styles.reorderLabel}>
                {group.label}
                {mark}
              </span>
              <Arrows
                what={`the ${group.label} group`}
                busy={busy}
                canEarlier={position > 0}
                canLater={position < groups.length - 1}
                onMove={(direction) => onMoveGroup(group.id, direction)}
              />
            </>
          ) : undefined,
          items: group.rows.map((row, rowIndex) => ({ row, rowIndex, last: rowIndex === group.rows.length - 1 })),
        };
      })}
      renderRow={({ row, rowIndex, last }) => {
        const isSelected = row.organization === selected;
        const item = <ServiceRow row={row} reordering={reordering} showStatus={showStatus} selected={isSelected} onSelect={onSelect} />;
        if (!reordering) return item;
        return (
          <div className={isSelected ? `${styles.reorderRow} ${styles.reorderSelected}` : styles.reorderRow}>
            {item}
            <Arrows
              what={row.name}
              busy={busy}
              canEarlier={rowIndex > 0}
              canLater={!last}
              onMove={(direction) => onMove(row.organization, direction)}
            />
          </div>
        );
      }}
    />
  );
}

/** One service in the list, redrawn only when it or its selection changed (PERF-011). */
type ServiceRowProps = {
  row: FoundService;
  reordering: boolean;
  showStatus: boolean;
  selected: boolean;
  onSelect: (organization: string) => void;
};

const ServiceRow = memo(function ServiceRow({ row, reordering, showStatus, selected, onSelect }: ServiceRowProps) {
  // The score's reasons, then marks for the guide and the category's source (GM-15.8, D-DS-151).
  const line = row.added ? "You added this" : row.reasons.length > 0 ? row.reasons.join(" · ") : rowLine(row);
  return (
    <SelectableRow
      flat
      title={row.name}
      detail={<RowDetail line={line} tag={null} />}
      trailing={
        reordering ? undefined : (
          <span className={styles.rowMarks}>
            <RowMarks marks={rowMarks(row)} />
            {showStatus && <span className={styles.rowStatus}>{row.statusLabel}</span>}
          </span>
        )
      }
      selected={selected}
      onSelect={() => onSelect(row.organization)}
    />
  );
}, sameServiceRow);

/** A row redraws only when what it shows changed: each read gives new row
 * objects, so a tick no longer redraws every row (PERF-011). */
function sameServiceRow(a: ServiceRowProps, b: ServiceRowProps): boolean {
  return (
    a.reordering === b.reordering &&
    a.showStatus === b.showStatus &&
    a.selected === b.selected &&
    a.onSelect === b.onSelect &&
    sameRow(a.row, b.row)
  );
}

// Stays mounted while hidden, so a half-typed name survives reorder mode.
/** The add link, its form, and the note when the name was already on the list. */
export function AddService({
  hidden = false,
  busy,
  onAdd,
  onAdded,
}: {
  hidden?: boolean;
  busy: boolean;
  onAdd: (name: string) => Promise<ServiceAdded | null>;
  /** Left out where there is no list to show the new row in yet. */
  onAdded?: (row: FoundService) => void;
}) {
  const [adding, setAdding] = useState(false);
  const [draft, setDraft] = useState("");
  const [listed, setListed] = useState<string | null>(null);

  async function add() {
    const result = await onAdd(draft);
    if (!result) return;
    const row = result.scan.services.find((item) => item.organization === result.organization);
    setDraft("");
    setAdding(false);
    setListed(result.alreadyListed ? `${row?.name ?? draft.trim()} is already on your list.` : null);
    if (row) onAdded?.(row);
  }

  if (hidden) return null;
  return (
    <>
      {listed && <p className={styles.listed}>{listed}</p>}
      {adding ? (
        <form
          className={styles.addForm}
          onSubmit={(event) => {
            event.preventDefault();
            void add();
          }}
        >
          <TextField
            className={styles.addInput}
            aria-label="Name of the service"
            placeholder="Name of the service"
            value={draft}
            autoFocus
            onChange={(event) => setDraft(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Escape") setAdding(false);
            }}
          />
          <Button type="submit" variant="primary" disabled={busy || draft.trim() === ""}>
            Add
          </Button>
          <Button variant="plain"
            onClick={() => {
              setAdding(false);
              setDraft("");
            }}
          >
            Cancel
          </Button>
        </form>
      ) : (
        <Button
          variant="text"
          size="small"
          onClick={() => {
            setAdding(true);
            setListed(null);
          }}
        >
          <Icon name="add" />
          Add a service
        </Button>
      )}
    </>
  );
}

/** A row's line, and its suggested task while it is to do (GM-34). */
function RowDetail({ line, tag }: { line: string; tag: string | null }) {
  return (
    <>
      {line}
      {tag && <span className={styles.rowTag}>{tag}</span>}
    </>
  );
}

/** The row's marks as labelled icons: each read with its row, its words on hover (D-DS-161). */
function RowMarks({ marks }: { marks: Mark[] }) {
  return (
    <>
      {marks.map((mark) => (
        <Icon key={mark.name} name={mark.name} tone={mark.tone} label={mark.label} />
      ))}
    </>
  );
}
