import { useState } from "react";

import { errorText } from "@freeorbit/plugin-client";

import { exportRequests } from "../../parts/exportRequests.ts";

/** The Requests toolbar's Export (DR-16): whether it is running, where it was saved, and the export itself. */
export function useRequestsExport(setError: (text: string | null) => void) {
  const [exporting, setExporting] = useState(false);
  const [saved, setSaved] = useState<string | null>(null);

  async function exportAll() {
    setError(null);
    setSaved(null);
    setExporting(true);
    try {
      // Say where it went, as a person expects after saving (E2E-001).
      const name = await exportRequests(null, "Downlink requests");
      if (name) setSaved(`Saved ${name}.`);
    } catch (err) {
      setError(errorText(err));
    } finally {
      setExporting(false);
    }
  }

  return { exporting, saved, exportAll };
}
