import { Link, Outlet, useRouterState } from "@tanstack/react-router";
import { useEffect, useRef, useState } from "react";

import { commands, errorText, unwrap, usePolled, type JobSnapshot } from "@dealphabet/plugin-client";
import { Icon } from "@dealphabet/ui-kit";

import { useAppState } from "../appState.tsx";
import { findPlugin } from "../plugins.ts";
import { RestoredNote } from "../routes/DataDialogs.tsx";
import styles from "./Shell.module.css";

const linkProps = {
  className: styles.link,
  activeProps: { className: `${styles.link} ${styles.active}` },
};

/**
 * The window from the App frames: the sidebar on the left (installed plugins,
 * Catalog, Settings), the page, and the status bar with running jobs along
 * the bottom, as in Dolphin.
 */
export function Shell() {
  return (
    <div className={styles.shell}>
      <Sidebar />
      <div className={styles.page}>
        <main className={styles.content}>
          <JourneyPlace />
          <Outlet />
        </main>
        <StatusBar />
      </div>
      <RestoredNote />
    </div>
  );
}

/**
 * Saves the open plugin and part. One write at a time, and a late reply writes the current place.
 * The item belongs to the page. Reopening the same part keeps it, so resume lands where the page left off.
 */
function JourneyPlace() {
  const pathname = useRouterState({ select: (state) => state.location.pathname });
  const { notePlace, getPlace } = useAppState();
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
      const last = getPlace();
      const item = last && last.pluginId === target.pluginId && last.part === target.part ? last.item : "";
      writing.current = true;
      void unwrap(commands.setJourneyPlace(target.pluginId, target.part, item))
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
          setError(errorText(err));
        });
    }

    save();
  }, [pathname, notePlace, getPlace]);

  if (!error) return null;
  return (
    <p role="alert" style={{ color: "var(--color-danger)" }}>
      {error}
    </p>
  );
}

/** The status bar: the first running job, its progress, and a link to its part, or "Nothing running". */
function StatusBar() {
  const [jobs, setJobs] = useState<JobSnapshot[]>([]);

  const { setState } = useAppState();
  const wasDownloading = useRef(false);
  // A missed poll leaves the bar as it was.
  usePolled(() => unwrap(commands.listJobs()), 1000, {
    onData: (next) => {
      // A finished model download changes whether the assistant is ready, on any page.
      const downloading = next.some((job) => job.pluginId === "app");
      if (wasDownloading.current && !downloading) void unwrap(commands.appState()).then(setState);
      wasDownloading.current = downloading;
      setJobs((prev) => (sameJobs(prev, next) ? prev : next));
    },
  });

  const visible = jobs.filter((job) => job.state === "running" || job.state === "paused");
  const job = visible[0];

  return (
    <footer className={styles.statusBar} aria-label="Activity">
      {!job ? (
        <>
          <Icon name="activity" />
          <span>Nothing running</span>
        </>
      ) : (
        <>
          <span className={styles.busy}>
            <Icon name={job.state === "paused" ? "pause" : "running"} />
          </span>
          <JobLink job={job} />
          {visible.length > 1 && <span className={styles.more}>and {visible.length - 1} more</span>}
          <span className={styles.percent}>{job.state === "paused" ? "Paused" : jobPercent(job)}</span>
          {job.total > 0 && (
            <span className={styles.bar} aria-hidden>
              <span style={{ width: `${Math.min(100, (job.done / job.total) * 100)}%` }} />
            </span>
          )}
        </>
      )}
    </footer>
  );
}

function JobLink({ job }: { job: JobSnapshot }) {
  // A job that belongs to the app, such as a model download, is shown in Settings.
  if (job.pluginId === "app") {
    return (
      <Link to="/settings" className={styles.job}>
        {job.title}
      </Link>
    );
  }
  if (job.part) {
    return (
      <Link to="/plugins/$pluginId/$part" params={{ pluginId: job.pluginId, part: job.part }} className={styles.job}>
        {job.title}
      </Link>
    );
  }
  return (
    <Link to="/plugins/$pluginId" params={{ pluginId: job.pluginId }} className={styles.job}>
      {job.title}
    </Link>
  );
}

function sameJobs(prev: JobSnapshot[], next: JobSnapshot[]): boolean {
  return JSON.stringify(prev) === JSON.stringify(next);
}

function jobPercent(job: JobSnapshot): string {
  if (job.total <= 0) return "Running";
  return `${Math.min(100, Math.round((job.done / job.total) * 100))}%`;
}

/** The left sidebar, as Dolphin's Places panel: plugins, then Catalog, with Settings at the bottom. */
function Sidebar() {
  const { state, plugins } = useAppState();
  const installed = plugins.filter((plugin) => plugin.installed);
  const enabled = installed.filter((plugin) => plugin.enabled);

  return (
    <nav className={styles.sidebar} aria-label="Dealphabet">
      <div className={styles.brand}>
        <span className={styles.logo} aria-hidden />
        Dealphabet
      </div>

      <div className={styles.sectionName}>Plugins</div>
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
            {findPlugin(plugin.manifest.id)?.icon ?? <Icon name="catalog" size="large" />}
            {plugin.manifest.name}
          </Link>
        ))
      )}

      <div className={styles.gap} />
      <Link to="/catalog" {...linkProps}>
        <Icon name="catalog" size="large" />
        Catalog
      </Link>

      <div className={styles.spacer} />
      <Link to="/settings" {...linkProps}>
        <Icon name="settings" size="large" />
        Settings
      </Link>
      <p className={state.assistantOn ? `${styles.note} ${styles.noteOn}` : styles.note}>
        <Icon name="assistant" />
        {!state.assistantOn ? "Assistant off" : state.assistantReady ? "Assistant on" : "Assistant getting ready"}
      </p>
    </nav>
  );
}
