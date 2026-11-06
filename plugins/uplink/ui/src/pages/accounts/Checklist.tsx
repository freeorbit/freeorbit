import { useEffect, useRef, useState } from "react";

import type { CategoryOption, FoundService, GmailServiceAdded, ListOrder } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, Icon, ListDetail, SectionLabel, SelectableRow } from "@freeorbit/ui-kit";

import { rowLine } from "../../format.ts";
import { suggestedTag } from "./suggestedTag.ts";
import { Arrows, FilterMenu, Progress, STATUS_COUNTS } from "./ChecklistControls.tsx";
import { groupRows, leadGroup, matchesFilter, nextRow, sortRows, type RowGroup } from "./checklistRows.ts";
import { OpenService } from "./OpenService.tsx";
import styles from "./Checklist.module.css";

const ROW_STATUS: Record<FoundService["status"], string> = {
  todo: "To do",
  done: "Done",
  unsubscribe: "Unsubscribe",
  "delete-account": "Delete account",
  skipped: "Skipped",
};

/** The checklist tab's list and the open service beside it, with filters, reorder mode, and adding or removing a service. */
export function Checklist({
  rows,
  order,
  categories,
  busy,
  onCategory,
  onStatus,
  onMove,
  onMoveGroup,
  onReset,
  onAdd,
  onRemove,
  onGuideChanged,
}: {
  rows: FoundService[];
  order: ListOrder;
  categories: CategoryOption[];
  busy: boolean;
  onCategory: (organization: string, categoryId: string) => void;
  onStatus: (organization: string, statusId: string) => void;
  onMove: (organization: string, direction: "earlier" | "later") => void;
  onMoveGroup: (categoryId: string, direction: "earlier" | "later") => void;
  onReset: () => void;
  onAdd: (name: string) => Promise<GmailServiceAdded | null>;
  onRemove: (organization: string) => Promise<boolean>;
  onGuideChanged: () => void;
}) {
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [reordering, setReordering] = useState(false);
  const [categoryFilter, setCategoryFilter] = useState("all");
  const [statusFilter, setStatusFilter] = useState("todo");
  const [collapsed, setCollapsed] = useState<Set<string>>(() => new Set());
  const [removing, setRemoving] = useState<FoundService | null>(null);
  const ordered = sortRows(rows);
  const usedCategories = categories.filter((category) => rows.some((row) => row.categoryId === category.id));
  const category = usedCategories.some((option) => option.id === categoryFilter) ? categoryFilter : "all";
  const shown = reordering ? ordered : ordered.filter((row) => matchesFilter(row, category, statusFilter));
  const groups = groupRows(shown);
  const lead = leadGroup(groups, order);
  const selected = shown.find((row) => row.organization === selectedId) ?? shown[0];
  const selectedAt = shown.findIndex((row) => row.organization === selected?.organization);
  const next = nextRow(shown, selectedAt);
  useEffect(() => {
    if (selected && selected.organization !== selectedId) setSelectedId(selected.organization);
  }, [selected, selectedId]);
  const panel = useRef<HTMLDivElement>(null);
  const openId = selected?.organization;
  const openCollapsed = selected ? collapsed.has(selected.categoryId) : false;
  useEffect(() => {
    panel.current?.querySelector('[role="option"][aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  }, [openId, openCollapsed]);

  function open(row: FoundService) {
    setSelectedId(row.organization);
    if (collapsed.has(row.categoryId)) {
      setCollapsed((before) => {
        const after = new Set(before);
        after.delete(row.categoryId);
        return after;
      });
    }
  }

  function toggle(groupId: string) {
    setCollapsed((before) => {
      const after = new Set(before);
      if (after.has(groupId)) after.delete(groupId);
      else after.add(groupId);
      return after;
    });
  }

  // A service just added may be hidden by a filter, so the filter gives way.
  function reveal(row: FoundService) {
    if (category !== "all" && row.categoryId !== category) setCategoryFilter("all");
    if (statusFilter !== "all" && row.status !== statusFilter) setStatusFilter("all");
    open(row);
  }

  return (
    <>
      <Progress rows={rows} active={statusFilter} />
      <ListDetail
        list={
          <div className={styles.listPanel} ref={panel}>
            <ChecklistToolbar
              order={order}
              reordering={reordering}
              busy={busy}
              category={category}
              categories={usedCategories}
              status={statusFilter}
              onCategory={setCategoryFilter}
              onStatus={setStatusFilter}
              onReordering={setReordering}
              onReset={onReset}
            />
            {shown.length === 0 && <p className={styles.emptyFilter}>No services match this filter.</p>}
            {groups.map((group, groupIndex) => (
              <ServiceGroup
                key={group.id}
                group={group}
                isLead={lead?.id === group.id}
                position={groupIndex}
                groupCount={groups.length}
                reordering={reordering}
                isCollapsed={!reordering && collapsed.has(group.id)}
                selected={selected?.organization}
                busy={busy}
                onToggle={() => toggle(group.id)}
                onSelect={setSelectedId}
                onMove={onMove}
                onMoveGroup={onMoveGroup}
              />
            ))}
            <AddService hidden={reordering} busy={busy} onAdd={onAdd} onAdded={reveal} />
          </div>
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
              onNext={() => next && open(next)}
              onRemove={() => setRemoving(selected)}
              onGuideChanged={onGuideChanged}
            />
          )
        }
      />
      {removing && (
        <ConfirmDialog
          title={`Remove ${removing.name}?`}
          confirmLabel="Remove"
          cancelLabel="Keep it"
          busy={busy}
          onConfirm={() => {
            void onRemove(removing.organization).then((gone) => {
              if (gone) setRemoving(null);
            });
          }}
          onCancel={() => setRemoving(null)}
        >
          <p className={styles.dialogLead}>
            {removing.name} comes off your checklist. Its status, and any guide you wrote for it, are deleted from
            this computer.
          </p>
          <p className={styles.dialogNote}>This does not contact {removing.name} or change your account there.</p>
        </ConfirmDialog>
      )}
    </>
  );
}

/** The bar over the list: the filters and order, or the order and Done in reorder mode. */
function ChecklistToolbar({
  order,
  reordering,
  busy,
  category,
  categories,
  status,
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
              <button type="button" className={styles.link} onClick={onReset} disabled={busy}>
                Use the suggested order
              </button>
            )}
            <button type="button" className={styles.done} onClick={() => onReordering(false)}>
              Done
            </button>
          </span>
        </div>
        <p className={styles.reorderNote}>Move a service, or a whole group.</p>
      </>
    );
  }
  return (
    <div className={styles.toolbar}>
      <div className={styles.toolbarMain}>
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
        </div>
        <span className={styles.orderLabel}>{orderLabel}</span>
      </div>
      <button type="button" className={styles.quiet} onClick={() => onReordering(true)}>
        Reorder
      </button>
    </div>
  );
}

/** One group of services: a collapsing head and its rows, or arrows on both in reorder mode. */
function ServiceGroup({
  group,
  isLead,
  position,
  groupCount,
  reordering,
  isCollapsed,
  selected,
  busy,
  onToggle,
  onSelect,
  onMove,
  onMoveGroup,
}: {
  group: RowGroup;
  isLead: boolean;
  position: number;
  groupCount: number;
  reordering: boolean;
  isCollapsed: boolean;
  selected: string | undefined;
  busy: boolean;
  onToggle: () => void;
  onSelect: (organization: string) => void;
  onMove: (organization: string, direction: "earlier" | "later") => void;
  onMoveGroup: (categoryId: string, direction: "earlier" | "later") => void;
}) {
  const label = isLead ? `${group.label} · Suggested first` : group.label;
  return (
    <div className={styles.group}>
      {reordering ? (
        <div className={styles.groupHead}>
          <SectionLabel>{label}</SectionLabel>
          <Arrows
            what={`the ${group.label} group`}
            busy={busy}
            canEarlier={position > 0}
            canLater={position < groupCount - 1}
            onMove={(direction) => onMoveGroup(group.id, direction)}
          />
        </div>
      ) : (
        <button type="button" className={styles.groupToggle} aria-expanded={!isCollapsed} onClick={onToggle}>
          <span className={styles.chevron} aria-hidden="true">
            <Icon name={isCollapsed ? "next" : "expanded"} />
          </span>
          <span className={styles.groupLabel}>{label}</span>
          <span className={styles.groupCount}>{group.rows.length}</span>
        </button>
      )}
      {!isCollapsed && (
        <div role="listbox" aria-label={group.label} className={styles.rows}>
          {group.rows.map((row, rowIndex) => {
            const isSelected = row.organization === selected;
            const item = (
              <SelectableRow
                key={row.organization}
                flat
                title={row.name}
                detail={<RowDetail line={row.added ? "You added this" : rowLine(row)} tag={suggestedTag(row)} />}
                trailing={reordering ? undefined : <span className={styles.rowStatus}>{ROW_STATUS[row.status]}</span>}
                selected={isSelected}
                onSelect={() => onSelect(row.organization)}
              />
            );
            if (!reordering) return item;
            return (
              <div
                key={row.organization}
                className={isSelected ? `${styles.reorderRow} ${styles.reorderSelected}` : styles.reorderRow}
              >
                {item}
                <Arrows
                  what={row.name}
                  busy={busy}
                  canEarlier={rowIndex > 0}
                  canLater={rowIndex < group.rows.length - 1}
                  onMove={(direction) => onMove(row.organization, direction)}
                />
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}

// Stays mounted while hidden, so a half-typed name survives reorder mode.
/** The add link, its form, and the note when the name was already on the list. */
function AddService({
  hidden,
  busy,
  onAdd,
  onAdded,
}: {
  hidden: boolean;
  busy: boolean;
  onAdd: (name: string) => Promise<GmailServiceAdded | null>;
  onAdded: (row: FoundService) => void;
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
    if (row) onAdded(row);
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
          <input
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
          <button
            type="button"
            className={styles.cancel}
            onClick={() => {
              setAdding(false);
              setDraft("");
            }}
          >
            Cancel
          </button>
        </form>
      ) : (
        <button
          type="button"
          className={styles.addLink}
          onClick={() => {
            setAdding(true);
            setListed(null);
          }}
        >
          + Add a service
        </button>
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
