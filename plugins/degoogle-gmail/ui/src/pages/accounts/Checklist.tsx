import { useEffect, useRef, useState } from "react";

import type { CategoryOption, FoundService, GmailServiceAdded, ListOrder } from "@dealphabet/plugin-client";
import { Button, ConfirmDialog, Icon, ListDetail, SectionLabel, SelectableRow } from "@dealphabet/ui-kit";

import { rowLine } from "../../format.ts";
import { Arrows, FilterMenu, Progress, STATUS_COUNTS } from "./ChecklistControls.tsx";
import { OpenService } from "./OpenService.tsx";
import styles from "./Checklist.module.css";

/** Groups the suggested order puts first. */
const PRIORITY = new Set(["finance", "government", "health"]);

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
  const [adding, setAdding] = useState(false);
  const [draft, setDraft] = useState("");
  const [listed, setListed] = useState<string | null>(null);
  const [removing, setRemoving] = useState<FoundService | null>(null);
  const ordered = [...rows].sort(
    (a, b) => a.groupPosition - b.groupPosition || a.position - b.position || a.name.localeCompare(b.name),
  );
  const usedCategories = categories.filter((category) => rows.some((row) => row.categoryId === category.id));
  const category = usedCategories.some((option) => option.id === categoryFilter) ? categoryFilter : "all";
  const shown = reordering
    ? ordered
    : ordered.filter(
        (row) =>
          (category === "all" || row.categoryId === category) &&
          (statusFilter === "all" || row.status === statusFilter),
      );
  const groups: { id: string; label: string; rows: FoundService[] }[] = [];
  for (const row of shown) {
    const last = groups[groups.length - 1];
    if (!last || last.id !== row.categoryId) {
      groups.push({ id: row.categoryId, label: row.category, rows: [row] });
    } else {
      last.rows.push(row);
    }
  }
  const lead = order === "suggested" ? groups.find((group) => PRIORITY.has(group.id)) : undefined;
  const selected = shown.find((row) => row.organization === selectedId) ?? shown[0];
  const selectedAt = shown.findIndex((row) => row.organization === selected?.organization);
  const next = shown.length > 1 ? shown[(selectedAt + 1) % shown.length] : undefined;
  useEffect(() => {
    if (selected && selected.organization !== selectedId) setSelectedId(selected.organization);
  }, [selected, selectedId]);
  const panel = useRef<HTMLDivElement>(null);
  const openId = selected?.organization;
  const openCollapsed = selected ? collapsed.has(selected.categoryId) : false;
  useEffect(() => {
    panel.current?.querySelector('[role="option"][aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  }, [openId, openCollapsed]);
  const orderLabel = order === "suggested" ? "Suggested order" : "Your order";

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

  async function add() {
    const result = await onAdd(draft);
    if (!result) return;
    const row = result.scan.services.find((item) => item.organization === result.organization);
    setDraft("");
    setAdding(false);
    setListed(result.alreadyListed ? `${row?.name ?? draft.trim()} is already on your list.` : null);
    if (row) {
      if (category !== "all" && row.categoryId !== category) setCategoryFilter("all");
      if (statusFilter !== "all" && row.status !== statusFilter) setStatusFilter("all");
      open(row);
    }
  }

  return (
    <>
      <Progress rows={rows} active={statusFilter} />
      <ListDetail
      list={
        <div className={styles.listPanel} ref={panel}>
          {reordering ? (
            <>
              <div className={styles.listBar}>
                <span className={styles.orderStrong}>{orderLabel}</span>
                <span className={styles.barActions}>
                  {order === "yours" && (
                    <button type="button" className={styles.link} onClick={onReset} disabled={busy}>
                      Use the suggested order
                    </button>
                  )}
                  <button type="button" className={styles.done} onClick={() => setReordering(false)}>
                    Done
                  </button>
                </span>
              </div>
              <p className={styles.reorderNote}>Move a service, or a whole group.</p>
            </>
          ) : (
            <div className={styles.toolbar}>
              <div className={styles.toolbarMain}>
                <div className={styles.filters}>
                  <FilterMenu
                    label="Category"
                    value={category}
                    options={[{ id: "all", label: "All categories" }, ...usedCategories]}
                    onChange={setCategoryFilter}
                  />
                  <FilterMenu
                    label="Status"
                    value={statusFilter}
                    options={[{ id: "all", label: "All statuses" }, ...STATUS_COUNTS]}
                    onChange={setStatusFilter}
                  />
                </div>
                <span className={styles.orderLabel}>{orderLabel}</span>
              </div>
              <button type="button" className={styles.quiet} onClick={() => setReordering(true)}>
                Reorder
              </button>
            </div>
          )}
          {shown.length === 0 && <p className={styles.emptyFilter}>No services match this filter.</p>}
          {groups.map((group, groupIndex) => {
            const label = lead?.id === group.id ? `${group.label} · Suggested first` : group.label;
            const isCollapsed = !reordering && collapsed.has(group.id);
            return (
              <div key={group.id} className={styles.group}>
                {reordering ? (
                  <div className={styles.groupHead}>
                    <SectionLabel>{label}</SectionLabel>
                    <Arrows
                      what={`the ${group.label} group`}
                      busy={busy}
                      canEarlier={groupIndex > 0}
                      canLater={groupIndex < groups.length - 1}
                      onMove={(direction) => onMoveGroup(group.id, direction)}
                    />
                  </div>
                ) : (
                  <button
                    type="button"
                    className={styles.groupToggle}
                    aria-expanded={!isCollapsed}
                    onClick={() => toggle(group.id)}
                  >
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
                      const isSelected = row.organization === selected?.organization;
                      const item = (
                        <SelectableRow
                          key={row.organization}
                          flat
                          title={row.name}
                          detail={row.added ? "You added this" : rowLine(row)}
                          trailing={
                            reordering ? undefined : <span className={styles.rowStatus}>{ROW_STATUS[row.status]}</span>
                          }
                          selected={isSelected}
                          onSelect={() => setSelectedId(row.organization)}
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
          })}
          {!reordering && listed && <p className={styles.listed}>{listed}</p>}
          {!reordering &&
            (adding ? (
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
            ))}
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
