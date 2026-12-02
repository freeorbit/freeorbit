import { useEffect, useMemo, useState } from "react";
import { useShutGroups } from "@freeorbit/ui-kit";

import type { CategoryOption, FoundService, ListOrder } from "@freeorbit/plugin-client";

import { filterRows, groupRows, leadGroup, matchesSearch, nextRow, sortRows } from "./checklistRows.ts";

/**
 * What the checklist shows (MOD-103): its filters and search, reorder mode, which groups
 * are closed, the open service and the next one, and the service waiting to
 * be removed. Opening a row in a closed group opens the group.
 */
export function useChecklistView(rows: FoundService[], order: ListOrder, categories: CategoryOption[]) {
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [reordering, setReordering] = useState(false);
  const [categoryFilter, setCategoryFilter] = useState("all");
  const [statusFilter, setStatusFilter] = useState("todo");
  const [search, setSearch] = useState("");
  // Show them: only the services the assistant's suggestions still mark (GM-42.11).
  const [onlySuggested, setOnlySuggested] = useState(false);
  const suggestedCount = useMemo(() => rows.filter((row) => row.categorySource === "assistant").length, [rows]);
  const suggestedOnly = onlySuggested && suggestedCount > 0;
  // The ui-kit's shut groups: a toggle, and open for the row gone to (MOD-324).
  const [collapsed, toggle, openGroup] = useShutGroups();
  const [removing, setRemoving] = useState<FoundService | null>(null);
  // Sorted once per change of rows, and filtered and grouped once per change
  // of the filters, not on every redraw, such as opening a row (PERF-011).
  const ordered = useMemo(() => sortRows(rows), [rows]);
  const usedCategories = useMemo(
    () => categories.filter((category) => rows.some((row) => row.categoryId === category.id)),
    [categories, rows],
  );
  const category = usedCategories.some((option) => option.id === categoryFilter) ? categoryFilter : "all";
  // Reorder mode moves the whole list, so neither the filters nor the search apply there.
  const { shown, hiddenMatches } = useMemo(() => {
    if (reordering) return { shown: ordered, hiddenMatches: 0 };
    if (suggestedOnly) return { shown: ordered.filter((row) => row.categorySource === "assistant"), hiddenMatches: 0 };
    return filterRows(ordered, search, category, statusFilter);
  }, [reordering, suggestedOnly, ordered, search, category, statusFilter]);
  const groups = useMemo(() => groupRows(shown), [shown]);
  const lead = leadGroup(groups, order, categories);
  const selected = shown.find((row) => row.organization === selectedId) ?? shown[0];
  const selectedAt = shown.findIndex((row) => row.organization === selected?.organization);
  const next = nextRow(shown, selectedAt);
  useEffect(() => {
    if (selected && selected.organization !== selectedId) setSelectedId(selected.organization);
  }, [selected, selectedId]);
  // The open row is scrolled into view by its windowed group's reveal (MOD-309).

  function open(row: FoundService) {
    setSelectedId(row.organization);
    openGroup(row.categoryId);
  }

  function searchAll() {
    setCategoryFilter("all");
    setStatusFilter("all");
  }

  // A service just added may be hidden by a filter or the search, so they give way.
  function showAdded(row: FoundService) {
    if (!matchesSearch(row, search)) setSearch("");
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
    search,
    setSearch,
    hiddenMatches,
    searchAll,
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
    open,
    toggle,
    showAdded,
    suggestedCount,
    suggestedOnly,
    setOnlySuggested,
  };
}
