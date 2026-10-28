import { Link, Outlet } from "@tanstack/react-router";

import { SectionLabel } from "@dealphabet/ui-kit";

import { useAppState } from "../appState.tsx";
import styles from "./Shell.module.css";

const linkProps = {
  className: styles.link,
  activeProps: { className: `${styles.link} ${styles.active}` },
};

/** The left sidebar from the App frames: installed plugins, Catalog, Activity, Settings. */
export function Shell() {
  const { state, plugins } = useAppState();
  const installed = plugins.filter((plugin) => plugin.installed);
  const enabled = installed.filter((plugin) => plugin.enabled);

  return (
    <div className={styles.shell}>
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
      <main className={styles.content}>
        <Outlet />
      </main>
    </div>
  );
}
