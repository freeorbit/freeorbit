import { Fragment, useState, type ReactNode } from "react";

import { counted, shortDate } from "../../text/format.ts";
import { Button } from "../../controls/Button/Button.tsx";
import { Icon } from "../Icon/Icon.tsx";
import styles from "./Guide.module.css";
import { StepNumber } from "../StepNumber/StepNumber.tsx";
import { Tooltip } from "../Tooltip/Tooltip.tsx";
import { guideLinkOpens } from "./guideLink.ts";

export interface GuideLinkItem {
  label: string;
  address: string;
}

export type GuideBodyItem = { form: "paragraph"; text: string } | { form: "steps"; steps: string[] };

export interface GuideSectionItem {
  heading: string;
  body: GuideBodyItem;
  links: GuideLinkItem[];
}

export interface GuideProps {
  sections: GuideSectionItem[];
  /** A link button was pressed. The guide stays where it was. */
  onOpenLink?: (address: string) => void;
  /** Draw a link some other way, such as a proposal's, which does not open. */
  renderLink?: (sectionIndex: number, linkIndex: number) => ReactNode;
  /** Sits on the first Steps header, or the first header when none has steps, such as "Check for newer steps". */
  stepsAction?: ReactNode;
  /** Sits under the last section, such as `GuideSources`. */
  footer?: ReactNode;
}

/** A guide address that does not open, as plain text after its label. */
function PlainLink({ link }: { link: GuideLinkItem }) {
  return (
    <span className={styles.plainLink}>
      {link.label}: {link.address}
    </span>
  );
}

/** What a section still says it holds: "2 steps · 1 link". `steps` is null for a paragraph. */
export function guideHolds(steps: number | null, links: number): string {
  const bits: string[] = [];
  if (steps !== null) bits.push(counted(steps, "step", "steps"));
  if (links > 0) bits.push(counted(links, "link", "links"));
  return bits.join(" · ");
}

/**
 * A service guide (APP-24): one bordered box of sections. Each has a heading,
 * a paragraph or numbered steps, and link buttons. Every section starts open.
 * Key it by the service so a collapse is forgotten when the user leaves.
 */
export function Guide({ sections, onOpenLink, renderLink, stepsAction, footer }: GuideProps) {
  const [collapsed, setCollapsed] = useState<Set<number>>(() => new Set());

  function toggle(index: number) {
    setCollapsed((before) => {
      const after = new Set(before);
      if (after.has(index)) after.delete(index);
      else after.add(index);
      return after;
    });
  }

  // A guide with no numbered steps still gets the action, on its first section (E2E-042).
  const firstSteps = Math.max(0, sections.findIndex((section) => section.body.form === "steps"));

  return (
    <div className={styles.box}>
      {sections.map((section, index) => {
        const open = !collapsed.has(index);
        const summary = guideHolds(section.body.form === "steps" ? section.body.steps.length : null, section.links.length);
        return (
          <section key={index} className={styles.section}>
            <div className={styles.headerRow}>
              <button type="button" className={styles.header} aria-expanded={open} onClick={() => toggle(index)}>
                <span className={styles.chevron}>
                  <Icon name={open ? "expanded" : "next"} />
                </span>
                <span className={styles.heading}>{section.heading}</span>
                {!open && summary && <span className={styles.holds}>{summary}</span>}
              </button>
              {index === firstSteps && stepsAction && <span className={styles.headerAction}>{stepsAction}</span>}
            </div>
            {open && (
              <div className={section.body.form === "steps" ? `${styles.body} ${styles.steps}` : styles.body}>
                {section.body.form === "paragraph" ? (
                  section.body.text && <p className={styles.text}>{section.body.text}</p>
                ) : (
                  <ol className={styles.stepList}>
                    {section.body.steps.map((step, n) => (
                      <li key={n} className={styles.step}>
                        <StepNumber>{n + 1}</StepNumber>
                        <span className={styles.text}>{step}</span>
                      </li>
                    ))}
                  </ol>
                )}
                {section.links.length > 0 && renderLink && (
                  <div className={styles.linkRows}>
                    {section.links.map((_, n) => (
                      <Fragment key={n}>{renderLink(index, n)}</Fragment>
                    ))}
                  </div>
                )}
                {section.links.length > 0 && !renderLink && (
                  <div className={styles.links}>
                    {section.links.map((link, n) =>
                      guideLinkOpens(link.address) ? (
                        <Tooltip key={n} text={link.address}>
                          <Button size="small" wrap onClick={() => onOpenLink?.(link.address)}>
                            {link.label}
                            <Icon name="external" size="small" />
                          </Button>
                        </Tooltip>
                      ) : (
                        <PlainLink key={n} link={link} />
                      ),
                    )}
                  </div>
                )}
              </div>
            )}
          </section>
        );
      })}
      {footer}
    </div>
  );
}

export interface GuideSourcesProps {
  sources: GuideLinkItem[];
  title?: string;
  /** `YYYY-MM-DD`, shown as "Checked 2 Nov 2026". */
  checked?: string | null;
  /** The word before the date: "Checked", or "Read" for pages the assistant read. */
  dateLabel?: string;
  /** A control at the line's end, such as Flag as wrong. */
  action?: ReactNode;
  /** A source was pressed. The guide stays where it was. */
  onOpen: (address: string) => void;
}

/**
 * The pages a guide came from (APP-24), as named links under its last section.
 * The whole address shows on hover and on keyboard focus. With no sources it
 * draws nothing.
 */
export function GuideSources({ sources, title = "Sources", checked, dateLabel = "Checked", action, onOpen }: GuideSourcesProps) {
  if (sources.length === 0 && !action) return null;
  return (
    <div className={styles.sources}>
      <span className={styles.sourcesTitle}>{title}</span>
      {sources.map((source) =>
        !guideLinkOpens(source.address) ? (
          <PlainLink key={source.address} link={source} />
        ) : (
        <Tooltip key={source.address} text={source.address}>
          <button type="button" className={styles.sourceLink} onClick={() => onOpen(source.address)}>
            {source.label}
          </button>
        </Tooltip>
        ),
      )}
      {checked && <span className={styles.checked}>{dateLabel} {shortDate(checked)}</span>}
      {action}
    </div>
  );
}

export interface GuideNoteProps {
  /** The pasted note, kept as written. */
  note: string;
  title?: string;
}

/** One pasted note in the same box as a guide, with no sections or buttons. */
export function GuideNote({ note, title = "Your note" }: GuideNoteProps) {
  return (
    <div className={`${styles.box} ${styles.note}`}>
      <div className={styles.noteHead}>
        <span className={styles.heading}>{title}</span>
        <span className={styles.holds}>Pasted text</span>
      </div>
      <p className={`${styles.text} ${styles.noteText}`}>{note}</p>
    </div>
  );
}
