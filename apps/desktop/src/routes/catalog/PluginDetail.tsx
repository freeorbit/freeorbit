import { useState } from "react";

import type { JourneyPlace, PluginCatalogCopy, PluginSummary_Serialize as PluginSummary } from "@freeorbit/plugin-client";
import { Button, counted, InfoList, InfoRow, Inset, insetClass, Pill, SectionLabel } from "@freeorbit/ui-kit";

import { permissionLines } from "./permissionLines.ts";
import { ToolUses } from "./ToolUses.tsx";
import { findPlugin } from "../../plugins.ts";
import { lineDeclined, moveDetail } from "./catalogParts.ts";
import styles from "./Catalog.module.css";

/** The plugin's detail: what it will use and its actions, or the turned-off view. */
export function PluginDetail({
  plugin,
  copy,
  place,
  declined,
  busy,
  onToggleLine,
  onOpen,
  onInstall,
  onNotNow,
  onEnabled,
  onAccept,
  onDelete,
  onUninstall,
}: {
  plugin: PluginSummary;
  copy: Required<PluginCatalogCopy> | null;
  place: JourneyPlace | null;
  declined: Set<string>;
  busy: boolean;
  onToggleLine: (id: string) => void;
  onOpen: () => void;
  onInstall: () => void;
  onNotNow: () => void;
  onEnabled: (enabled: boolean) => void;
  onAccept: () => void;
  onDelete: () => void;
  onUninstall: () => void;
}) {
  if (plugin.installed && !plugin.enabled) {
    return (
      <TurnedOff
        version={plugin.manifest.version}
        storedLabel={plugin.stored_label}
        turnedOff={copy?.turnedOff ?? ""}
        whileOff={copy?.whileOff ?? ""}
        deleteHint={copy?.deleteHint ?? ""}
        busy={busy}
        newLines={plugin.new_lines}
        name={plugin.manifest.name}
        onAccept={onAccept}
        onTurnOn={() => onEnabled(true)}
        onDelete={onDelete}
        onUninstall={onUninstall}
      />
    );
  }
  const partLabel = (part: string) => findPlugin(plugin.manifest.id)?.parts.find((item) => item.id === part)?.label;
  return (
    <>
      <p className={styles.about}>{plugin.manifest.summary}</p>
      <div className={styles.facts}>
        <Pill>Built in</Pill>
        <Pill>Version {plugin.manifest.version}</Pill>
        <Pill tone="accent">Works without AI</Pill>
      </div>
      {plugin.installed && (
        <Inset className={styles.move}>
          <div className={styles.moveText}>
            <div className={styles.moveTitle}>Your move</div>
            <p className={styles.moveDetail}>{moveDetail(place, plugin.manifest.id, partLabel)}</p>
          </div>
          <Button variant="primary" onClick={onOpen} disabled={busy}>
            Open
          </Button>
        </Inset>
      )}
      <WhatItUses plugin={plugin} declined={declined} onToggleLine={onToggleLine} />
      {plugin.installed && <ToolUses pluginId={plugin.manifest.id} />}
      {plugin.installed ? (
        <div className={styles.bar}>
          <Button onClick={() => onEnabled(false)} disabled={busy}>
            Turn off
          </Button>
          <span className={styles.hint}>Hides it and keeps your data.</span>
          <div className={styles.barActions}>
            <Button variant="danger" onClick={onUninstall} disabled={busy}>
              Uninstall
            </Button>
          </div>
        </div>
      ) : (
        <div className={styles.actions}>
          <Button variant="primary" onClick={onInstall} disabled={busy}>
            Install
          </Button>
          <Button onClick={onNotNow} disabled={busy}>
            Not now
          </Button>
          <span className={styles.hint}>Installing does not turn the assistant on.</span>
          {plugin.stored_label !== "" && (
            <>
              <span className={styles.hint}>Data from last time is still on this computer.</span>
              <Button variant="danger" onClick={onDelete} disabled={busy}>
                Delete data
              </Button>
            </>
          )}
        </div>
      )}
    </>
  );
}

/** What the plugin will use, a line each, with Decline on what can be left out before install. */
function WhatItUses({
  plugin,
  declined,
  onToggleLine,
}: {
  plugin: PluginSummary;
  declined: Set<string>;
  onToggleLine: (id: string) => void;
}) {
  // Once installed, tool lines have their own section and choices.
  const uses = permissionLines(plugin.manifest).filter(
    (line) => !plugin.installed || !line.id.startsWith("tool:"),
  );
  return (
    <div className={styles.uses}>
      <SectionLabel>What it will use</SectionLabel>
      <InfoList variant="joined" label="What it will use">
        {uses.map((line) => (
          <InfoRow
            key={line.id}
            title={line.title}
            detail={line.detail}
            trailing={
              <span className={styles.lineMeta}>
                {!plugin.installed && (
                  <Button size="small"
                    className={styles.decline}
                    aria-pressed={declined.has(line.id)}
                    aria-label={`${declined.has(line.id) ? "Include" : "Decline"} ${line.title}`}
                    onClick={() => onToggleLine(line.id)}
                  >
                    {declined.has(line.id) ? "Include" : "Decline"}
                  </Button>
                )}
                <span className={styles.tag}>{line.trailing}</span>
                {lineDeclined(plugin, line, declined) && <span className={styles.declinedTag}>Declined</span>}
              </span>
            }
          />
        ))}
      </InfoList>
    </div>
  );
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
        <Inset className={styles.kept}>
          <div>
            <div className={styles.keptTitle}>Your data is kept</div>
            <p className={styles.keptDetail}>{turnedOff}</p>
          </div>
          <Button variant="primary" onClick={onTurnOn} disabled={busy}>
            Turn on
          </Button>
        </Inset>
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
      <div className={styles.keptTitle}>
        This version asks for {lines.length === 1 ? "one more thing" : counted(lines.length, "more thing", "more things")}
      </div>
      <p className={styles.keptDetail}>
        The app updated, and {name} stays off until you decide. Your data is kept either way.
      </p>
      <p className={styles.keptLabel}>New</p>
      <ul className={insetClass(false, styles.consequence)}>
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
