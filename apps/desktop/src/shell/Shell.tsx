import { Link, Outlet, useRouterState } from "@tanstack/react-router";
import { type RefObject, useEffect, useMemo, useRef, useState } from "react";

import {
  commands,
  errorText,
  onOpenAssistant,
  percent,
  unwrap,
  useLive,
  JOBS,
  type JobSnapshot,
} from "@freeorbit/plugin-client";
import { ASSISTANT_LIMITS, ErrorLine, Icon, linkClass, PaneHandle, Progress, usePaneWidth, widthVar } from "@freeorbit/ui-kit";

import { useAppState } from "../app/appState.tsx";
import { findPlugin } from "../plugins.ts";
import { RestoredNote } from "../parts/DataDialogs.tsx";
import { AppLogo } from "./AppLogo.tsx";
import { AssistantPanel } from "./assistant/AssistantPanel.tsx";
import { HandoverDialog } from "./HandoverDialog.tsx";
import styles from "./Shell.module.css";
import { settingsLink } from "../routes/settings/sections.ts";

// The owner of jobs that are the app's, not a plugin's.
const APP_JOBS = "app";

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
  const { state } = useAppState();
  const [panelOpen, setPanelOpen] = useState(false);
  const pathname = useRouterState({ select: (router) => router.location.pathname });
  const pluginId = /^\/plugins\/([^/]+)/.exec(pathname)?.[1] ?? null;
  const open = state.assistantOn && panelOpen;
  const page = useRef<HTMLDivElement>(null);
  useEffect(() => onOpenAssistant(() => setPanelOpen(true)), []);

  return (
    <div className={styles.shell}>
      <Sidebar />
      {/* A page's header keeps clear of the button while the panel is closed (UI-017). */}
      <div ref={page} className={state.assistantOn && !open ? `${styles.page} ${styles.clearToggle}` : styles.page}>
        <main className={styles.content}>
          <JourneyPlace />
          <Outlet />
        </main>
        <StatusBar />
      </div>
      {open && <AssistantSide page={page} pluginId={pluginId} />}
      {state.assistantOn && <AssistantToggle open={open} onToggle={() => setPanelOpen(!open)} />}
      <RestoredNote />
      <HandoverDialog />
    </div>
  );
}

/**
 * The assistant panel with its pane handle (D-DS-042). The width lives here,
 * not in the shell, so a drag redraws only the handle; the page is watched
 * because it resizes when the panel opens, closes, or the window changes.
 */
function AssistantSide({ page, pluginId }: { page: RefObject<HTMLDivElement | null>; pluginId: string | null }) {
  const panel = useRef<HTMLElement>(null);
  const assistant = usePaneWidth("app.assistant", "Resize the assistant panel", ASSISTANT_LIMITS, "start", (node) => {
    const size = panel.current?.offsetWidth ?? 0;
    return { size, room: node.offsetWidth + size };
  });
  const { observe } = assistant;
  useEffect(() => {
    observe(page.current);
    return () => observe(null);
  }, [observe, page]);
  // Keyed on the plugin, so its live reads start again for the new one (ERR-077).
  // Made once per plugin, so a drag does not redraw the chat.
  const body = useMemo(() => <AssistantPanel key={pluginId ?? "app"} ref={panel} pluginId={pluginId} />, [pluginId]);
  return (
    <div className={styles.assistantSide} style={widthVar("--assistant-width", assistant.width)}>
      <PaneHandle {...assistant.handle} className={styles.assistantEdge} />
      {body}
    </div>
  );
}

/**
 * Opens and closes the assistant panel. It stays in the window's corner either
 * way, so it lands in the panel's header. Outlined is closed, and filled is open.
 */
function AssistantToggle({ open, onToggle }: { open: boolean; onToggle: () => void }) {
  const label = open ? "Close assistant" : "Open assistant";
  return (
    <button
      type="button"
      className={open ? `${styles.toggle} ${styles.toggleOn}` : styles.toggle}
      aria-label={label}
      aria-pressed={open}
      title={label}
      onClick={onToggle}
    >
      <Icon name="assistant" size="large" />
    </button>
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
    // An address with no plugin behind it has no place to keep, and the page says so (D-DS-105).
    if (!findPlugin(match[1] ?? "")) {
      setError(null);
      return;
    }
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

  return <ErrorLine text={error} />;
}

/** The status bar: the first running job, its progress, and a link to its part, or "Nothing running". */
function StatusBar() {
  const [jobs, setJobs] = useState<JobSnapshot[]>([]);

  const { setState } = useAppState();
  const wasDownloading = useRef(false);
  // A failed read leaves the bar as it was.
  useLive(() => unwrap(commands.listJobs()), JOBS, {
    onData: (next) => {
      // A finished model download changes whether the assistant is ready, on any page.
      const downloading = next.some((job) => job.pluginId === APP_JOBS);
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
          <span className={styles.percent}>{job.state === "paused" ? "Paused" : percent(job.done, job.total)}</span>
          {job.total > 0 && (
            <Progress className={styles.bar} label="How far it has run" value={job.done} max={job.total} decorative />
          )}
        </>
      )}
    </footer>
  );
}

/** A job's title, with its message beside it when that is a count, such as "1,204 copied" (37n). */
function jobWords(job: JobSnapshot): string {
  return /^\d/.test(job.message) ? `${job.title} · ${job.message}` : job.title;
}

/** A running job in the status bar, as a link to its page. */
function JobLink({ job }: { job: JobSnapshot }) {
  // The app's one job, the model download, is shown in Settings, under Assistant.
  if (job.pluginId === APP_JOBS) {
    return (
      <Link {...settingsLink("assistant")} className={linkClass("quiet", styles.job)}>
        {jobWords(job)}
      </Link>
    );
  }
  if (job.part) {
    return (
      <Link to="/plugins/$pluginId/$part" params={{ pluginId: job.pluginId, part: job.part }} className={linkClass("quiet", styles.job)}>
        {jobWords(job)}
      </Link>
    );
  }
  return (
    <Link to="/plugins/$pluginId" params={{ pluginId: job.pluginId }} className={linkClass("quiet", styles.job)}>
      {jobWords(job)}
    </Link>
  );
}

/** Whether a read changed nothing, so the bar need not draw again. */
function sameJobs(prev: JobSnapshot[], next: JobSnapshot[]): boolean {
  return JSON.stringify(prev) === JSON.stringify(next);
}

/** The left sidebar, as Dolphin's Places panel: plugins, then Catalog, with Settings at the bottom. */
function Sidebar() {
  const { plugins } = useAppState();
  const installed = plugins.filter((plugin) => plugin.installed);
  const enabled = installed.filter((plugin) => plugin.enabled);

  return (
    <nav className={styles.sidebar} aria-label="Freeorbit">
      <div className={styles.brand} data-tauri-drag-region="deep">
        <AppLogo size={22} />
        Freeorbit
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
    </nav>
  );
}
