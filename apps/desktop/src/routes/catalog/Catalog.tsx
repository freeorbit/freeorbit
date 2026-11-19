import { type JourneyPlace, type PluginSummary_Serialize as PluginSummary } from "@freeorbit/plugin-client";
import { ErrorLine, ListDetail, PageHeader, Pill, SectionLabel, SelectableRow } from "@freeorbit/ui-kit";

import { findPlugin } from "../../plugins.ts";
import { DeleteDialog, UninstallDialog } from "./CatalogDialogs.tsx";
import { pluginNote } from "./catalogParts.ts";
import { PluginDetail } from "./PluginDetail.tsx";
import { useCatalogActions } from "./useCatalogActions.ts";
import styles from "./Catalog.module.css";

// Shown on the frame, not plugins. They cannot be selected or installed. A placeholder until a plugin's Step 1 picks the next one: docs/log/open-questions.md, "Which plugins come after Downlink" (UI-012).
const LATER = [
  { name: "Leave Google Drive", detail: "Not built yet." },
  { name: "Leave Google Photos", detail: "Not built yet." },
];

const INSTALL_LEAD =
  "Plugins that help you leave a service. Pick one to see what it will use before you install it.";
const INSTALLED_LEAD =
  "Plugins that help you leave a service. Installed plugins are listed in the sidebar until you turn them off.";


// app-catalog-install, app-catalog-off, and the two confirm frames.
// APP-03 lists built-in plugins. APP-04 reviews each manifest line.
// APP-06 turns a plugin off without deleting data. APP-07 uninstalls it.
// APP-08 deletes the data, from the turned-off plugin or after an uninstall
// that kept it. APP-09 opens the journey. APP-05 is app-catalog-new-permission:
// a plugin an update left off, until the user accepts its new line.
export function Catalog() {
  const {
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
  } = useCatalogActions();


  return (
    <div className={styles.page}>
      <PageHeader path={[{ label: "Catalog" }]} title="Catalog" lead={installed.length > 0 ? INSTALLED_LEAD : INSTALL_LEAD} />
      <ListDetail
        pane={{ id: "app.catalog", label: "Resize the plugin list" }}
        list={
          <>
            {installed.length > 0 && (
              <PluginGroup
                label="Installed"
                plugins={installed}
                selectedId={selected?.manifest.id}
                place={place}
                onSelect={select}
              />
            )}
            {available.length > 0 && (
              <PluginGroup
                label="Built in"
                plugins={available}
                selectedId={selected?.manifest.id}
                place={place}
                onSelect={select}
              />
            )}
            <div className={styles.group}>
              <SectionLabel>Coming later</SectionLabel>
              {LATER.map((item) => (
                <div key={item.name} className={styles.later}>
                  <div className={styles.laterTitle}>{item.name}</div>
                  <div className={styles.laterDetail}>{item.detail}</div>
                </div>
              ))}
            </div>
          </>
        }
        detail={
          selected && (
            <>
              <h2 className={styles.name}>
                {findPlugin(selected.manifest.id)?.icon}
                {selected.manifest.name}
              </h2>
              <PluginDetail
                plugin={selected}
                copy={copy}
                place={place}
                declined={declined}
                busy={busy}
                onToggleLine={toggle}
                onOpen={openMove}
                onInstall={install}
                onNotNow={notNow}
                onEnabled={setEnabled}
                onAccept={acceptLines}
                onDelete={() => openDialog("delete")}
                onUninstall={() => openDialog("uninstall")}
              />
              {!dialog && <ErrorLine text={error} className={styles.error} />}
            </>
          )
        }
      />
      {selected && dialog === "uninstall" && (
        <UninstallDialog
          name={selected.manifest.name}
          copy={copy}
          deleteToo={deleteToo}
          busy={busy}
          error={error}
          onDeleteToo={setDeleteToo}
          onConfirm={uninstall}
          onCancel={() => setDialog(null)}
        />
      )}
      {selected && dialog === "delete" && (
        <DeleteDialog
          name={selected.manifest.name}
          copy={copy}
          busy={busy}
          error={error}
          onConfirm={deleteData}
          onCancel={() => setDialog(null)}
        />
      )}
    </div>
  );
}

function PluginGroup({
  label,
  plugins,
  selectedId,
  place,
  onSelect,
}: {
  label: string;
  plugins: PluginSummary[];
  selectedId: string | undefined;
  place: JourneyPlace | null;
  onSelect: (id: string) => void;
}) {
  return (
    <div className={styles.group}>
      <SectionLabel>{label}</SectionLabel>
      <div role="listbox" aria-label={label} className={styles.choices}>
        {plugins.map((plugin) => (
          <SelectableRow
            key={plugin.manifest.id}
            title={plugin.manifest.name}
            leading={findPlugin(plugin.manifest.id)?.icon}
            detail={pluginNote(plugin, place)}
            selected={plugin.manifest.id === selectedId}
            onSelect={() => onSelect(plugin.manifest.id)}
            trailing={
              plugin.new_lines.length > 0 ? (
                <Pill tone="accent">Your OK</Pill>
              ) : (
                <Pill tone={plugin.installed && plugin.enabled ? "accent" : "neutral"}>
                  {plugin.installed ? (plugin.enabled ? "Installed" : "Off") : "Not installed"}
                </Pill>
              )
            }
          />
        ))}
      </div>
    </div>
  );
}
