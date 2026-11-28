import type { ReactNode } from "react";

import { Icon } from "../../content/Icon/Icon.tsx";
import { TextLink } from "../../content/Link/Link.tsx";
import styles from "./PageHeader.module.css";

/** One step of the path above a page title. The last step is the page itself. */
export interface PathStep {
  label: string;
  href?: string;
}

export interface PageHeaderProps {
  /** Small line above the title on a page with no shell, such as "Before you start". */
  eyebrow?: ReactNode;
  /**
   * Where the page sits, after "Freeorbit", such as the plugin then the part.
   * A page in the shell passes it, and the header becomes the toolbar strip.
   */
  path?: PathStep[];
  title: string;
  /** A status beside the title, usually a Pill. */
  status?: ReactNode;
  /** One short explanation. In the toolbar it sits beside the title. */
  lead?: ReactNode;
  /** Buttons at the toolbar's end, such as Export. Only in the toolbar. */
  actions?: ReactNode;
}

/**
 * The top of a page. In the shell it is the Breeze toolbar strip: the path,
 * as Dolphin's location bar, then the title, its status, and the lead
 * (docs/design/design-system.md, "Pieces"). The strip reaches
 * the window's edges only from the page's own top level, so a page keeps any
 * width limit on what sits under the header, never on a box around it.
 */
export function PageHeader({ eyebrow, path, title, status, lead, actions }: PageHeaderProps) {
  if (!path) {
    return (
      <header className={styles.header} data-tauri-drag-region="deep">
        {eyebrow && <div className={styles.eyebrow}>{eyebrow}</div>}
        <h1 className={styles.title}>{title}</h1>
        {lead && <p className={styles.lead}>{lead}</p>}
      </header>
    );
  }
  const steps: PathStep[] = [{ label: "Freeorbit" }, ...path];
  return (
    <header className={styles.toolbar} data-tauri-drag-region="deep">
      <nav className={styles.path} aria-label="Path">
        {steps.map((step, index) => (
          <span key={`${index}-${step.label}`} className={styles.step}>
            {index > 0 && <Icon name="next" />}
            {step.href ? <TextLink href={step.href}>{step.label}</TextLink> : <span>{step.label}</span>}
          </span>
        ))}
      </nav>
      <h1 className={styles.title}>{title}</h1>
      {status}
      {lead && <p className={styles.barLead}>{lead}</p>}
      {actions && <div className={styles.actions}>{actions}</div>}
    </header>
  );
}
