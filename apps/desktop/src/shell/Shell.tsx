import { Link, Outlet, useRouterState } from "@tanstack/react-router";
import { useEffect, useRef, useState } from "react";

import { commands, unwrap } from "@dealphabet/plugin-client";
import { SectionLabel } from "@dealphabet/ui-kit";

import { useAppState } from "../appState.tsx";
import styles from "./Shell.module.css";

const linkProps = {
  className: styles.link,
  activeProps: { className: `${styles.link} ${styles.active}` },
};

/** The left sidebar from the App frames: installed plugins, Catalog, Activity, Settings. */
export function Shell() {
  return (
    <div className={styles.shell}>
      <Sidebar />
      <main className={styles.content}>
        <JourneyPlace />
        <Outlet />
      </main>
    </div>
  );
}

/** Saves the open plugin and part. One write at a time, and a late reply writes the current place. */
function JourneyPlace() {
  const pathname = useRouterState({ select: (state) => state.location.pathname });
  const { notePlace } = useAppState();
  const [error, setError] = useState<string | null>(null);
  const desired = useRef({ pluginId: "", part: "" });
  const writing = useRef(false);

  useEffect(() => {
    const match = /^\/plugins\/([^/]+)(?:\/([^/]+))?$/.exec(pathname);
    if (!match) return;
    desired.current = { pluginId: match[1] ?? "", part: match[2] ?? "" };

    function save() {
      if (writing.current) return;
      const target = desired.current;
      writing.current = true;
      void unwrap(commands.setJourneyPlace(target.pluginId, target.part, ""))
        .then((place) => {
          writing.current = false;
          const now = desired.current;
          if (now.pluginId !== target.pluginId || now.part !== target.part) {
            save();
            return;
          }
          setError(null);
          notePlace(place);
        })
        .catch((err: unknown) => {
          writing.current = false;
          const now = desired.current;
          if (now.pluginId !== target.pluginId || now.part !== target.part) {
            save();
            return;
          }
          setError(err instanceof Error ? err.message : String(err));
        });
    }

    save();
  }, [pathname, notePlace]);

  if (!error) return null;
  return (
    <p role="alert" style={{ color: "var(--color-danger)" }}>
      {error}
    </p>
  );
}

function Sidebar() {
  const { state, plugins } = useAppState();
  const installed = plugins.filter((plugin) => plugin.installed);
  const enabled = installed.filter((plugin) => plugin.enabled);

  return (
    <nav className={styles.sidebar} aria-label="Dealphabet">
        <div className={styles.brand}>Dealphabet</div>

        <div className={styles.indent}>
          <SectionLabel>Plugins</SectionLabel>
        </div>
        {enabled.length === 0 ? (
          <p className={styles.empty}>{installed.length === 0 ? "None installed yet" : "None turned on"}</p>
        ) : (
          enabled.map((plugin) => (
            <Link
              key={plugin.manifest.id}
              to="/plugins/$pluginId"
              params={{ pluginId: plugin.manifest.id }}
              {...linkProps}
            >
              {plugin.manifest.name}
            </Link>
          ))
        )}

        <div className={styles.gap} />
        <Link to="/catalog" {...linkProps}>
          Catalog
        </Link>

        <div className={styles.spacer} />
        <section className={styles.activity} aria-label="Activity">
          <SectionLabel>Activity</SectionLabel>
          <div>Nothing running</div>
        </section>
        <Link to="/settings" {...linkProps}>
          Settings
        </Link>
        <p className={styles.note}>{state.assistantOn ? "Assistant on" : "Assistant off"}</p>
      </nav>
  );
}
