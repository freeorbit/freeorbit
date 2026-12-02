import type { ShipPreview } from "@freeorbit/plugin-client/dev-bindings";
import { insetClass, SectionLabel } from "@freeorbit/ui-kit";
import { shortDate } from "@freeorbit/ui-kit/format";

import { lineDiff } from "./lineDiff.ts";
import styles from "./Ship.module.css";

// gm-guides-ship, -ship-panel, -ship-many: one service's file now and after,
// with what is written, what never is, and what stays here (GM-41). Loaded
// only in a developer build (D-GM-136).
export function ShipFile({ preview }: { preview: ShipPreview }) {
  const diff = lineDiff(preview.before ?? "", preview.after);
  const panel = preview.source !== "run";
  return (
    <>
      {panel && (
        <p className={styles.panel}>
          {preview.edited
            ? "Your own guide, from the side panel. You edited it since it was found: the file holds your edits and the sources still in it."
            : "Your own guide, from the side panel. The day you saved it is its checked date."}
        </p>
      )}
      <div className={styles.ship}>
        <div>
          <SectionLabel>{preview.before === null ? "Now, not in the catalog" : "Now"}</SectionLabel>
          <div className={insetClass()}>
            <pre className={styles.code}>
            {diff.before.map((line, n) => (
              <span key={n} className={line.changed ? styles.del : undefined}>
                {line.text + "\n"}
              </span>
            ))}
          </pre>
          </div>
        </div>
        <div>
          <SectionLabel>
            After, {preview.source === "panel" ? "saved" : "checked"} by you {shortDate(preview.checked)}
          </SectionLabel>
          <div className={insetClass()}>
            <pre className={styles.code}>
            {diff.after.map((line, n) => (
              <span key={n} className={line.changed ? styles.add : undefined}>
                {line.text + "\n"}
              </span>
            ))}
          </pre>
          </div>
        </div>
      </div>
      <p className={styles.note}>
        Written: name, public domains, category, the guide's tasks, sources, and the {panel ? "checked or saved date" : "checked date"}. Never
        written: message counts, kinds, mail dates, addresses, your unsubscribe links, or your flags.
      </p>
      {preview.offSite.length > 0 && (
        <p className={styles.note}>Off the service's own domains, kept as a source but not as a domain: {preview.offSite.join(", ")}.</p>
      )}
      {preview.leftOut.length > 0 && (
        <p className={styles.note}>Stays on this computer: {preview.leftOut.join(", ")}. Our guides never cover these.</p>
      )}
    </>
  );
}
