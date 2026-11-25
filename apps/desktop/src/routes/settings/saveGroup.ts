import type { AppState } from "@freeorbit/plugin-client";

/** A Settings group that saves through the page's one `save`, so each change applies to the whole app at once. */
export type SaveGroupProps = { busy: boolean; save: (action: () => Promise<AppState>) => Promise<boolean> };
