import { Link, Outlet, useRouterState } from "@tanstack/react-router";
import { useEffect, useRef, useState } from "react";

import { commands, unwrap, type JobSnapshot } from "@dealphabet/plugin-client";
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
          setError(err instanceof Error ? err.message : String(err));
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

function Activity() {
  const [jobs, setJobs] = useState<JobSnapshot[]>([]);

  useEffect(() => {
    let gone = false;
    let timer = 0;
    async function tick() {
      try {
        const next = await unwrap(commands.listJobs());
        if (!gone) {
          setJobs((prev) => (sameJobs(prev, next) ? prev : next));
        }
      } catch {
        // A missed poll leaves the box as it was.
      }
      if (!gone) timer = window.setTimeout(() => void tick(), 1000);
    }
    void tick();
    return () => {
      gone = true;
      window.clearTimeout(timer);
    };
  }, []);

  const visible = jobs.filter((job) => job.state === "running" || job.state === "paused");

  return (
    <section className={styles.activity} aria-label="Activity">
      <SectionLabel>Activity</SectionLabel>
      {visible.length === 0 ? (
        <div className={styles.idle}>Nothing running</div>
      ) : (
        visible.map((job) => <JobLink key={job.id} job={job} />)
      )}
    </section>
  );
}

function JobLink({ job }: { job: JobSnapshot }) {
  const body = (
    <>
      <span className={styles.jobTitle}>{job.title}</span>
      <span className={styles.jobMeta}>{job.state === "paused" ? "Paused" : jobPercent(job)}</span>
    </>
  );
  if (job.part) {
    return (
      <Link to="/plugins/$pluginId/$part" params={{ pluginId: job.pluginId, part: job.part }} className={styles.job}>
        {body}
      </Link>
    );
  }
  return (
    <Link to="/plugins/$pluginId" params={{ pluginId: job.pluginId }} className={styles.job}>
      {body}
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
        <Activity />
        <Link to="/settings" {...linkProps}>
          Settings
        </Link>
        <p className={styles.note}>{state.assistantOn ? "Assistant on" : "Assistant off"}</p>
      </nav>
  );
}
