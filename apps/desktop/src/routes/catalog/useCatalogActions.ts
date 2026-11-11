import { useState } from "react";
import { useNavigate } from "@tanstack/react-router";

import { commands, unwrap, useAction } from "@freeorbit/plugin-client";

import { useAppState } from "../../app/appState.tsx";
import { catalogCopy } from "./catalogCopy.ts";

/** The catalog's open dialog: uninstall, or delete the data. */
export type CatalogDialog = "uninstall" | "delete";

/**
 * The catalog's selection, its declined lines, its dialogs, and each action
 * on the selected plugin (MOD-102). Each action refreshes the list after.
 */
export function useCatalogActions() {
  const { plugins, place, refresh } = useAppState();
  const navigate = useNavigate();
  const [selectedId, setSelectedId] = useState(plugins[0]?.manifest.id ?? "");
  const [declined, setDeclined] = useState<Set<string>>(() => new Set());
  const { busy, error, setError, run: act } = useAction();
  const [dialog, setDialog] = useState<CatalogDialog | null>(null);
  const [deleteToo, setDeleteToo] = useState(false);

  const selected = plugins.find((plugin) => plugin.manifest.id === selectedId) ?? plugins[0];
  const installed = plugins.filter((plugin) => plugin.installed);
  const available = plugins.filter((plugin) => !plugin.installed);
  const copy = selected ? catalogCopy(selected.manifest.id) : null;

  function select(id: string) {
    setSelectedId(id);
    setDeclined(new Set());
    setError(null);
    setDialog(null);
  }

  function toggle(id: string) {
    setError(null);
    setDeclined((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }

  function notNow() {
    setDeclined(new Set());
    setError(null);
  }

  function openDialog(next: CatalogDialog) {
    setError(null);
    setDeleteToo(false);
    setDialog(next);
  }

  const run = (action: () => Promise<unknown>) =>
    act(async () => {
      await action();
      setDeclined(new Set());
      setDialog(null);
      await refresh();
    });

  function install() {
    if (!selected) return;
    void run(() => unwrap(commands.installPlugin(selected.manifest.id, [...declined])));
  }

  function setEnabled(enabled: boolean) {
    if (!selected) return;
    void run(() => unwrap(commands.setPluginEnabled(selected.manifest.id, enabled)));
  }

  function acceptLines() {
    if (!selected) return;
    void run(() => unwrap(commands.acceptPluginLines(selected.manifest.id)));
  }

  function uninstall() {
    if (!selected) return;
    void run(() => unwrap(commands.uninstallPlugin(selected.manifest.id, deleteToo)));
  }

  function deleteData() {
    if (!selected) return;
    void run(() => unwrap(commands.deletePluginData(selected.manifest.id)));
  }

  function openMove() {
    if (!selected) return;
    const here = place?.pluginId === selected.manifest.id ? place : null;
    if (here?.part) {
      void navigate({
        to: "/plugins/$pluginId/$part",
        params: { pluginId: selected.manifest.id, part: here.part },
      });
      return;
    }
    void navigate({ to: "/plugins/$pluginId", params: { pluginId: selected.manifest.id } });
  }

  return {
    plugins,
    place,
    selected,
    installed,
    available,
    copy,
    declined,
    dialog,
    setDialog,
    deleteToo,
    setDeleteToo,
    busy,
    error,
    select,
    toggle,
    notNow,
    openDialog,
    install,
    setEnabled,
    acceptLines,
    uninstall,
    deleteData,
    openMove,
  };
}
