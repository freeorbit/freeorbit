// Which data a batch of changes touches (D-APP-081). Kept apart from the
// hook so it runs without the app.

/** One plugin's changed tables in a batch; `*` means some table. */
export interface Changed {
  plugin: string;
  tables: string[];
}

/**
 * What a page shows depends on: a plugin's data, or only some of its tables.
 * The app's own database is the plugin "app", with its "job" table for job
 * progress, and a plugin's chat is that plugin's "chat". Core's names for
 * them are held to these by `tools/check/data-changed.test.mjs`.
 */
export interface Watch {
  plugin: string;
  tables?: string[];
}

/** Job progress, in the app's own database. */
export const JOBS: Watch = { plugin: "app", tables: ["job"] };

/** The app's settings, read by model status and Claude's state. */
export const SETTINGS: Watch = { plugin: "app", tables: ["settings", "claude_spend"] };

/** A plugin's own data, for a page that shows no job's progress. */
export function pluginData(plugin: string): Watch[] {
  return [{ plugin }];
}

/**
 * A plugin's own data and the progress of jobs. Only a page that shows a
 * job's progress watches the job table, which a running job writes up to
 * four times a second (PERF-026).
 */
export function pluginJobs(plugin: string): Watch[] {
  return [{ plugin }, JOBS];
}

/** A plugin's conversation with the assistant: replies, drafts, proposals. */
export function pluginChat(plugin: string): Watch {
  return { plugin, tables: ["chat"] };
}

/** Whether a batch touches what any of `watches` shows. */
export function touches(batch: Changed[], watches: Watch[]): boolean {
  return batch.some((changed) =>
    watches.some(
      (watch) =>
        watch.plugin === changed.plugin &&
        (!watch.tables ||
          changed.tables.includes("*") ||
          changed.tables.some((table) => watch.tables?.includes(table))),
    ),
  );
}

