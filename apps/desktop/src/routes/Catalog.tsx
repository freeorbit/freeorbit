import { useState } from "react";
import { useNavigate } from "@tanstack/react-router";

import { commands, errorText, unwrap } from "@dealphabet/plugin-client";
import {
  Button,
  ConfirmDialog,
  InfoList,
  InfoRow,
  ListDetail,
  PageHeader,
  Pill,
  SectionLabel,
  SelectableRow,
} from "@dealphabet/ui-kit";

import { useAppState } from "../appState.tsx";
import { permissionLines } from "../permissionLines.ts";
import { findPlugin } from "../plugins.ts";
import { catalogCopy } from "../catalogCopy.ts";
import styles from "./Catalog.module.css";

// Shown on the frame, not plugins. They cannot be selected or installed.
const LATER = [
  { name: "Leave Google Drive", detail: "Not built yet." },
  { name: "Leave Google Photos", detail: "Not built yet." },
];

const INSTALL_LEAD =
  "Plugins that help you leave a service. Pick one to see what it will use before you install it.";
const INSTALLED_LEAD =
  "Plugins that help you leave a service. Installed plugins are listed in the sidebar until you turn them off.";

type Dialog = "uninstall" | "delete";

// app-catalog-install, app-catalog-off, and the two confirm frames.
// APP-03 lists built-in plugins. APP-04 reviews each manifest line.
// APP-06 turns a plugin off without deleting data. APP-07 uninstalls it.
// APP-08 deletes the data, from the turned-off plugin or after an uninstall
// that kept it. APP-09 opens the journey. APP-05 is app-catalog-new-permission:
// a plugin an update left off, until the user accepts its new line.
export function Catalog() {
  const { plugins, place, refresh } = useAppState();
  const navigate = useNavigate();
  const [selectedId, setSelectedId] = useState(plugins[0]?.manifest.id ?? "");
  const [declined, setDeclined] = useState<Set<string>>(() => new Set());
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [dialog, setDialog] = useState<Dialog | null>(null);
  const [deleteToo, setDeleteToo] = useState(false);

  const selected = plugins.find((plugin) => plugin.manifest.id === selectedId) ?? plugins[0];
  const installed = plugins.filter((plugin) => plugin.installed);
  const available = plugins.filter((plugin) => !plugin.installed);
  const lines = selected ? permissionLines(selected.manifest) : [];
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

  function openDialog(next: Dialog) {
    setError(null);
    setDeleteToo(false);
    setDialog(next);
  }

  async function run(action: () => Promise<unknown>) {
    setBusy(true);
    setError(null);
    try {
      await action();
      setDeclined(new Set());
      setDialog(null);
      await refresh();
    } catch (err) {
      setError(errorText(err));
    } finally {
      setBusy(false);
    }
  }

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

  return (
    <div className={styles.page}>
      <PageHeader path={[{ label: "Catalog" }]} title="Catalog" lead={installed.length > 0 ? INSTALLED_LEAD : INSTALL_LEAD} />
      <ListDetail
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
              <h2 className={styles.name}>{selected.manifest.name}</h2>
              {selected.installed && !selected.enabled ? (
                <TurnedOff
                  version={selected.manifest.version}
                  storedLabel={selected.stored_label}
                  turnedOff={copy?.turnedOff ?? ""}
                  whileOff={copy?.whileOff ?? ""}
                  deleteHint={copy?.deleteHint ?? ""}
                  busy={busy}
                  newLines={selected.new_lines}
                  name={selected.manifest.name}
                  onAccept={acceptLines}
                  onTurnOn={() => setEnabled(true)}
                  onDelete={() => openDialog("delete")}
                  onUninstall={() => openDialog("uninstall")}
                />
              ) : (
                <>
                  <p className={styles.about}>{selected.manifest.summary}</p>
                  <div className={styles.facts}>
                    <Pill>Built in</Pill>
                    <Pill>Version {selected.manifest.version}</Pill>
                    <Pill tone="accent">Works without AI</Pill>
                  </div>
                  {selected.installed && (
                    <div className={styles.move}>
                      <div className={styles.moveText}>
                        <div className={styles.moveTitle}>Your move</div>
                        <p className={styles.moveDetail}>{moveDetail(place, selected.manifest.id)}</p>
                      </div>
                      <Button variant="primary" onClick={openMove} disabled={busy}>
                        Open
                      </Button>
                    </div>
                  )}
                  <div className={styles.uses}>
                    <SectionLabel>What it will use</SectionLabel>
                    <InfoList variant="joined" label="What it will use">
                      {lines.map((line) => {
                        const isDeclined =
                          declined.has(line.id) ||
                          (selected.installed &&
                            line.optional &&
                            selected.declined_ai_tools.includes(line.id.slice("ai:".length)));
                        return (
                          <InfoRow
                            key={line.id}
                            title={line.title}
                            detail={line.detail}
                            trailing={
                              <span className={styles.lineMeta}>
                                {!selected.installed && (
                                  <Button
                                    className={styles.decline}
                                    aria-pressed={declined.has(line.id)}
                                    aria-label={`${declined.has(line.id) ? "Include" : "Decline"} ${line.title}`}
                                    onClick={() => toggle(line.id)}
                                  >
                                    {declined.has(line.id) ? "Include" : "Decline"}
                                  </Button>
                                )}
                                <span className={styles.tag}>{line.trailing}</span>
                                {isDeclined && <span className={styles.declinedTag}>Declined</span>}
                              </span>
                            }
                          />
                        );
                      })}
                    </InfoList>
                  </div>
                  {selected.installed ? (
                    <div className={styles.bar}>
                      <Button onClick={() => setEnabled(false)} disabled={busy}>
                        Turn off
                      </Button>
                      <span className={styles.hint}>Hides it and keeps your data.</span>
                      <div className={styles.barActions}>
                        <Button variant="danger" onClick={() => openDialog("uninstall")} disabled={busy}>
                          Uninstall
                        </Button>
                      </div>
                    </div>
                  ) : (
                    <div className={styles.actions}>
                      <Button variant="primary" onClick={install} disabled={busy}>
                        Install
                      </Button>
                      <Button onClick={notNow} disabled={busy}>
                        Not now
                      </Button>
                      <span className={styles.hint}>Installing does not turn the assistant on.</span>
                      {selected.stored_label !== "" && (
                        <>
                          <span className={styles.hint}>Data from last time is still on this computer.</span>
                          <Button variant="danger" onClick={() => openDialog("delete")} disabled={busy}>
                            Delete data
                          </Button>
                        </>
                      )}
                    </div>
                  )}
                </>
              )}
              {error && !dialog && (
                <p role="alert" className={styles.error}>
                  {error}
                </p>
              )}
            </>
          )
        }
      />
      {selected && dialog === "uninstall" && (
        <ConfirmDialog
          title={`Uninstall ${selected.manifest.name}?`}
          confirmLabel="Uninstall"
          busy={busy}
          onConfirm={uninstall}
          onCancel={() => setDialog(null)}
        >
          <p className={styles.dialogLead}>{copy?.uninstallLead}</p>
          <div className={styles.options} role="radiogroup" aria-label="What happens to saved data">
            <Choice
              checked={!deleteToo}
              title="Keep my data"
              detail={copy?.keepData ?? ""}
              onSelect={() => setDeleteToo(false)}
            />
            <Choice
              checked={deleteToo}
              title="Delete my data too"
              detail={copy?.deleteData ?? ""}
              onSelect={() => setDeleteToo(true)}
            />
          </div>
          {error && (
            <p role="alert" className={styles.error}>
              {error}
            </p>
          )}
        </ConfirmDialog>
      )}
      {selected && dialog === "delete" && (
        <ConfirmDialog
          title={`Delete ${selected.manifest.name} data?`}
          confirmLabel="Delete data"
          busy={busy}
          onConfirm={deleteData}
          onCancel={() => setDialog(null)}
        >
          <p className={styles.dialogLead}>
            This cannot be undone. If you want to come back to this move later, back it up first in Settings.
          </p>
          <p className={styles.removedLabel}>Deleted from this computer</p>
          <ul className={styles.consequence}>
            {(copy?.deleted ?? []).map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ul>
          <p className={styles.keptLabel}>Not deleted</p>
          <ul className={styles.consequence}>
            {(copy?.kept ?? []).map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ul>
          {error && (
            <p role="alert" className={styles.error}>
              {error}
            </p>
          )}
        </ConfirmDialog>
      )}
    </div>
  );
}

function moveDetail(place: ReturnType<typeof useAppState>["place"], pluginId: string): string {
  if (!place || place.pluginId !== pluginId) return "Not started.";
  if (place.part === "") return "Left off on the overview.";
  const part = findPlugin(pluginId)?.parts.find((item) => item.id === place.part);
  const where = part?.label ?? place.part;
  return place.item ? `Left off on ${where}, at ${place.item}.` : `Left off on ${where}.`;
}

function TurnedOff({
  version,
  storedLabel,
  turnedOff,
  whileOff,
  deleteHint,
  busy,
  newLines,
  name,
  onAccept,
  onTurnOn,
  onDelete,
  onUninstall,
}: {
  version: string;
  storedLabel: string;
  turnedOff: string;
  whileOff: string;
  deleteHint: string;
  busy: boolean;
  newLines: string[];
  name: string;
  onAccept: () => void;
  onTurnOn: () => void;
  onDelete: () => void;
  onUninstall: () => void;
}) {
  const asking = newLines.length > 0;
  return (
    <>
      <div className={styles.facts}>
        <Pill>{asking ? "Off until you accept" : "Turned off"}</Pill>
        <Pill>Version {version}</Pill>
      </div>
      {asking ? (
        <NewLines name={name} lines={newLines} busy={busy} onAccept={onAccept} />
      ) : (
        <div className={styles.kept}>
          <div>
            <div className={styles.keptTitle}>Your data is kept</div>
            <p className={styles.keptDetail}>{turnedOff}</p>
          </div>
          <Button variant="primary" onClick={onTurnOn} disabled={busy}>
            Turn on
          </Button>
        </div>
      )}
      <div className={styles.uses}>
        <SectionLabel>While it is off</SectionLabel>
        <InfoList variant="joined" label="While it is off">
          <InfoRow title={whileOff} trailing="No" />
          <InfoRow title="Shows in the sidebar" trailing="No" />
          <InfoRow
            title="Saved on this computer"
            trailing={<span className={styles.tag}>{storedLabel === "" ? "None" : `${storedLabel}, kept`}</span>}
          />
        </InfoList>
      </div>
      <div className={styles.bar}>
        <span className={styles.hint}>{deleteHint}</span>
        <div className={styles.barActions}>
          <Button variant="danger" onClick={onDelete} disabled={busy}>
            Delete data
          </Button>
          <Button variant="danger" onClick={onUninstall} disabled={busy}>
            Uninstall
          </Button>
        </div>
      </div>
    </>
  );
}

// APP-05: Keep it off changes nothing, so it only says so.
function NewLines({
  name,
  lines,
  busy,
  onAccept,
}: {
  name: string;
  lines: string[];
  busy: boolean;
  onAccept: () => void;
}) {
  const [keptOff, setKeptOff] = useState(false);
  return (
    <div className={styles.newLines}>
      <div className={styles.keptTitle}>This version asks for one more thing</div>
      <p className={styles.keptDetail}>
        The app updated, and {name} stays off until you decide. Your data is kept either way.
      </p>
      <p className={styles.keptLabel}>New</p>
      <ul className={styles.consequence}>
        {lines.map((line) => (
          <li key={line}>{line}</li>
        ))}
      </ul>
      <div className={styles.newLinesActions}>
        <Button variant="primary" onClick={onAccept} disabled={busy}>
          Accept and turn on
        </Button>
        {keptOff ? (
          <span className={styles.hint}>It stays off. You can accept here at any time.</span>
        ) : (
          <Button onClick={() => setKeptOff(true)} disabled={busy}>
            Keep it off
          </Button>
        )}
      </div>
    </div>
  );
}

function Choice({
  checked,
  title,
  detail,
  onSelect,
}: {
  checked: boolean;
  title: string;
  detail: string;
  onSelect: () => void;
}) {
  return (
    <label className={checked ? `${styles.choice} ${styles.choiceOn}` : styles.choice}>
      <input type="radio" checked={checked} onChange={onSelect} />
      <span>
        <span className={styles.choiceTitle}>{title}</span>
        <span className={styles.choiceDetail}>{detail}</span>
      </span>
    </label>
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
  plugins: ReturnType<typeof useAppState>["plugins"];
  selectedId: string | undefined;
  place: ReturnType<typeof useAppState>["place"];
  onSelect: (id: string) => void;
}) {
  return (
    <div className={styles.group}>
      <SectionLabel>{label}</SectionLabel>
      <div role="listbox" aria-label={label} className={styles.choices}>
        {plugins.map((plugin) => {
          const off = plugin.installed && !plugin.enabled;
          return (
            <SelectableRow
              key={plugin.manifest.id}
              title={plugin.manifest.name}
              detail={
                plugin.new_lines.length > 0
                  ? "Needs your OK. Your data is kept."
                  : off
                    ? "Turned off. Your data is kept."
                    : place?.pluginId === plugin.manifest.id
                      ? "Your move is in progress."
                      : plugin.manifest.summary
              }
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
          );
        })}
      </div>
    </div>
  );
}
