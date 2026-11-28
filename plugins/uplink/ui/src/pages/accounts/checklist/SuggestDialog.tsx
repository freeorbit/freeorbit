import { useEffect, useState } from "react";

import { commands, errorText, unwrap, type SuggestPreview, type SuggestService } from "@freeorbit/plugin-client";
import { ConfirmDialog, ErrorLine, Placeholder } from "@freeorbit/ui-kit";

import { dollars } from "../../../text/format.ts";
import text from "../accountsText.module.css";
import { SentList } from "../SentList.tsx";

// gm-accounts-suggest. What is sent for each service, never more, and the
// estimate, before Suggest categories sends anything (GM-42.3). It is the
// run's Ask each time prompt: one yes covers its requests (D-GM-119). The
// yes sends back the services as listed, so a row found after the list was
// read (SEC-117), or one whose domains changed since (SEC-119), is not sent.
export function SuggestDialog({
  busy,
  error,
  onSuggest,
  onCancel,
}: {
  busy: boolean;
  error: string | null;
  onSuggest: (services: SuggestService[]) => void;
  onCancel: () => void;
}) {
  const [preview, setPreview] = useState<SuggestPreview | null>(null);
  const [readError, setReadError] = useState<string | null>(null);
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
  const title =
    services.length === 1 ? "Suggest a category for 1 service?" : `Suggest categories for ${services.length} services?`;

  return (
    <ConfirmDialog
      title={preview ? title : "Suggest categories?"}
      tone="primary"
      busy={busy || !preview}
      confirmLabel="Suggest categories"
      onConfirm={() => onSuggest(services)}
      onCancel={onCancel}
    >
      {!preview ? (
        readError ? <ErrorLine text={readError} /> : <Placeholder state="loading">Reading the checklist…</Placeholder>
      ) : (
        <>
          <p className={text.secondary}>
            Claude, Sonnet, suggests a category for each service, and whether you likely have an account there. Each
            suggestion is marked until you confirm it or move the service. A category you set is never changed.
          </p>
          <SentList
            items={services}
            rowKey={(service) => service.organization}
            name={(service) => service.name}
            sent={(service) => service.domains.join(", ")}
            never="Never sent: your mail, subjects, message counts, years, or any address."
          />
          <span className={text.field}>
            <span className={text.secondary}>Estimate</span>
            <span className={text.strong}>
              about {dollars(preview.estimateCents)}, at most {dollars(preview.mostCents)}
            </span>
          </span>
          <p className={text.muted}>
            Billed to your Claude account. A service whose answer fails stays as it was, and nothing is retried on its
            own.
          </p>
          <ErrorLine text={error} />
        </>
      )}
    </ConfirmDialog>
  );
}
