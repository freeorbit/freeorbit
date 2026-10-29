import type { ReactNode } from "react";

import styles from "./PartHeader.module.css";

export interface PartHeaderProps {
  /** The plugin's name, the breadcrumb's way back. */
  plugin: string;
  /** Where the plugin's overview is, such as "#/plugins/degoogle-gmail". */
  pluginHref: string;
  /** The part's name, in the breadcrumb and as the page title. */
  title: string;
  /** A status beside the title, usually a Pill. */
  pill?: ReactNode;
  /** One short explanation under the title. */
  lead?: ReactNode;
}

/** The top of a part page: breadcrumb back to the plugin, title with its status, and the lead (decision 2026-10-27). */
export function PartHeader({ plugin, pluginHref, title, pill, lead }: PartHeaderProps) {
  return (
    <header>
      <div className={styles.crumb}>
        <a href={pluginHref}>{plugin}</a>
        <span> / </span>
        <span>{title}</span>
      </div>
      <div className={styles.titleRow}>
        <h1 className={styles.title}>{title}</h1>
        {pill}
      </div>
      {lead && <p className={styles.lead}>{lead}</p>}
    </header>
  );
}
