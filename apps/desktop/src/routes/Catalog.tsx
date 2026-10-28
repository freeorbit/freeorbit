import { useState } from "react";

import { commands, unwrap } from "@dealphabet/plugin-client";
import {
  Button,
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
import styles from "./Catalog.module.css";

// Shown on the frame, not plugins. They cannot be selected or installed.
const LATER = [
  { name: "Leave Google Drive", detail: "Not built yet." },
  { name: "Leave Google Photos", detail: "Not built yet." },
];

const INSTALL_LEAD =
  "Plugins that help you leave a service. Pick one to see what it will use before you install it.";
const INSTALLED_LEAD =
  "Plugins that help you leave a service. Installed plugins are listed in the sidebar.";

// app-catalog-install. APP-03 lists built-in plugins. APP-04 reviews each
// manifest line before install. Declining an optional AI tool still installs.
// Declining a required line cancels the install and names that line.
export function Catalog() {
  const { plugins, refresh } = useAppState();
  const [selectedId, setSelectedId] = useState(plugins[0]?.manifest.id ?? "");
  const [declined, setDeclined] = useState<Set<string>>(() => new Set());
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const selected = plugins.find((plugin) => plugin.manifest.id === selectedId) ?? plugins[0];
  const installed = plugins.filter((plugin) => plugin.installed);
  const available = plugins.filter((plugin) => !plugin.installed);
  const lines = selected ? permissionLines(selected.manifest) : [];

  function select(id: string) {
    setSelectedId(id);
    setDeclined(new Set());
    setError(null);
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

  async function install() {
    if (!selected) return;
    setBusy(true);
    setError(null);
    try {
      await unwrap(commands.installPlugin(selected.manifest.id, [...declined]));
      setDeclined(new Set());
      await refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className={styles.page}>
      <PageHeader title="Catalog" lead={installed.length > 0 ? INSTALLED_LEAD : INSTALL_LEAD} />
      <ListDetail
        list={
          <>
            {installed.length > 0 && (
              <PluginGroup label="Installed" plugins={installed} selectedId={selected?.manifest.id} onSelect={select} />
            )}
            {available.length > 0 && (
              <PluginGroup label="Built in" plugins={available} selectedId={selected?.manifest.id} onSelect={select} />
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
              <p className={styles.about}>{selected.manifest.summary}</p>
              <div className={styles.facts}>
                <Pill>Built in</Pill>
                <Pill>Version {selected.manifest.version}</Pill>
                <Pill tone="accent">Works without AI</Pill>
              </div>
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
                <p className={styles.installedNote}>Installed. It is listed in the sidebar.</p>
              ) : (
                <div className={styles.actions}>
                  <Button variant="primary" onClick={install} disabled={busy}>
                    Install
                  </Button>
                  <Button onClick={notNow} disabled={busy}>
                    Not now
                  </Button>
                  <span className={styles.hint}>Installing does not turn the assistant on.</span>
                </div>
              )}
              {error && (
                <p role="alert" className={styles.error}>
                  {error}
                </p>
              )}
            </>
          )
        }
      />
    </div>
  );
}

function PluginGroup({
  label,
  plugins,
  selectedId,
  onSelect,
}: {
  label: string;
  plugins: ReturnType<typeof useAppState>["plugins"];
  selectedId: string | undefined;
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
            detail={plugin.manifest.summary}
            selected={plugin.manifest.id === selectedId}
            onSelect={() => onSelect(plugin.manifest.id)}
            trailing={
              <Pill tone={plugin.installed ? "accent" : "neutral"}>
                {plugin.installed ? "Installed" : "Not installed"}
              </Pill>
            }
          />
        ))}
      </div>
    </div>
  );
}
