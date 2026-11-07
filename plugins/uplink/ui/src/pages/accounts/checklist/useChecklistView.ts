import { useEffect, useRef, useState } from "react";

import type { CategoryOption, FoundService, ListOrder } from "@freeorbit/plugin-client";

import { groupRows, leadGroup, matchesFilter, nextRow, sortRows } from "./checklistRows.ts";

/**
 * What the checklist shows (MOD-103): its filters, reorder mode, which groups
 * are closed, the open service and the next one, and the service waiting to
 * be removed. Opening a row in a closed group opens the group.
 */
export function useChecklistView(rows: FoundService[], order: ListOrder, categories: CategoryOption[]) {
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

  return {
    reordering,
    setReordering,
    category,
    setCategoryFilter,
    statusFilter,
    setStatusFilter,
    collapsed,
    removing,
    setRemoving,
    usedCategories,
    shown,
    groups,
    lead,
    selected,
    setSelectedId,
    next,
    panel,
    open,
    toggle,
    reveal,
  };
}
