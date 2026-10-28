import type { ComponentType } from "react";
import { useEffect, useState } from "react";

import { commands, unwrap } from "@dealphabet/plugin-client";
import { PageHeader } from "@dealphabet/ui-kit";

// A part page before its own chunk. The breadcrumb is the way back. Opening
// it still records the journey as in progress.
export function placeholder(label: string): ComponentType {
  function Placeholder() {
    const [error, setError] = useState<string | null>(null);

    useEffect(() => {
      let gone = false;
      void unwrap(commands.gmailStartJourney()).catch((err: unknown) => {
        if (!gone) setError(err instanceof Error ? err.message : String(err));
      });
      return () => {
        gone = true;
      };
    }, []);

    return (
      <>
        <PageHeader
          eyebrow={
            <a href="#/plugins/degoogle-gmail" style={{ color: "inherit", textDecoration: "none" }}>
              De-Google Gmail
            </a>
          }
          title={label}
          lead="Not started."
        />
        {error && (
          <p role="alert" style={{ color: "var(--color-danger)" }}>
            {error}
          </p>
        )}
      </>
    );
  }
  Placeholder.displayName = `Placeholder(${label})`;
  return Placeholder;
}
