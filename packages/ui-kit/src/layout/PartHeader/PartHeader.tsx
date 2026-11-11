import type { ReactNode } from "react";

import { PageHeader } from "../PageHeader/PageHeader.tsx";

export interface PartHeaderProps {
  /** The plugin's name, the path's way back. */
  plugin: string;
  /** Where the plugin's overview is, such as "#/plugins/uplink". */
  pluginHref: string;
  /** The part's name, in the path and as the page title. */
  title: string;
  /** A status beside the title, usually a Pill. */
  pill?: ReactNode;
  /** One short explanation beside the title. */
  lead?: ReactNode;
  /** Buttons at the toolbar's end, such as Export. */
  actions?: ReactNode;
}

/** The top of a part page: the toolbar strip with the path back to the plugin (decision 2026-10-30). */
export function PartHeader({ plugin, pluginHref, title, pill, lead, actions }: PartHeaderProps) {
  return (
    <PageHeader path={[{ label: plugin, href: pluginHref }, { label: title }]} title={title} status={pill} lead={lead} actions={actions} />
  );
}
