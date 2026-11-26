import { useEffect, useState } from "react";

import { commands, errorText, unwrap, type SuggestPreview, type SuggestService } from "@freeorbit/plugin-client";
import { Button, ConfirmDialog, ErrorLine, Placeholder, Row, Rows, WindowedRows } from "@freeorbit/ui-kit";

import { dollars } from "./guidesText.ts";
import styles from "./Guides.module.css";

// gm-accounts-suggest. What is sent for each service, never more, and the
// estimate, before Suggest categories sends anything (GM-42.3). It is the
// run's Ask each time prompt: one yes covers its requests (D-GM-119).
export function SuggestDialog({
  busy,
  error,
  onSuggest,
  onCancel,
}: {
  busy: boolean;
  error: string | null;
  onSuggest: () => void;
  onCancel: () => void;
}) {
  const [preview, setPreview] = useState<SuggestPreview | null>(null);
  const [readError, setReadError] = useState<string | null>(null);
  const [all, setAll] = useState(false);
  useEffect(() => {
    let gone = false;
    void unwrap(commands.uplinkSuggestPreview()).then(
      (next) => !gone && setPreview(next),
      (err) => !gone && setReadError(errorText(err)),
    );
    return () => {
      gone = true;
    };
  }, []);
  const services = preview?.services ?? [];
  const shown = all ? services : services.slice(0, 2);
  const title =
    services.length === 1 ? "Suggest a category for 1 service?" : `Suggest categories for ${services.length} services?`;

  return (
    <ConfirmDialog
      title={preview ? title : "Suggest categories?"}
      tone="primary"
      busy={busy || !preview}
      confirmLabel="Suggest categories"
      onConfirm={onSuggest}
      onCancel={onCancel}
    >
      {!preview ? (
        readError ? <ErrorLine text={readError} /> : <Placeholder state="loading">Reading the checklist…</Placeholder>
      ) : (
        <>
          <p className={styles.secondary}>
            Claude, Sonnet, suggests a category for each service, and whether you likely have an account there. Each
            suggestion is marked until you confirm it or move the service. A category you set is never changed.
          </p>
          <p className={styles.label}>What is sent, for each service</p>
          {all ? (
            <WindowedRows
              className={`${styles.sentRows} ${styles.sentList}`}
              items={shown}
              rowKey={(service) => service.domains[0] ?? service.name}
              estimate={28}
              renderRow={(service) => <SentRow service={service} />}
            />
          ) : (
            <Rows className={styles.sentRows}>
              {shown.map((service) => (
                <SentRow key={service.domains[0] ?? service.name} service={service} />
              ))}
              {services.length > 2 && (
                <Row compact className={styles.sentRow}>
                  <span className={styles.strong}>and {services.length - 2} more</span>
                  <Button variant="text" size="small" onClick={() => setAll(true)}>
                    Show all {services.length}
                  </Button>
                </Row>
              )}
            </Rows>
          )}
          <p className={styles.muted}>Never sent: your mail, subjects, message counts, years, or any address.</p>
          <span className={styles.field}>
            <span className={styles.secondary}>Estimate</span>
            <span className={styles.strong}>
              about {dollars(preview.estimateCents)}, at most {dollars(preview.mostCents)}
            </span>
          </span>
          <p className={styles.muted}>
            Billed to your Claude account. A service whose answer fails stays as it was, and nothing is retried on its
            own.
          </p>
          <ErrorLine text={error} />
        </>
      )}
    </ConfirmDialog>
  );
}

/** One service as it is sent: its name from the scan, then its domains. */
function SentRow({ service }: { service: SuggestService }) {
  return (
    <Row compact className={styles.sentRow}>
      <span className={styles.strong}>{service.name}</span>
      <span className={styles.secondary}>{service.domains.join(", ")}</span>
    </Row>
  );
}
