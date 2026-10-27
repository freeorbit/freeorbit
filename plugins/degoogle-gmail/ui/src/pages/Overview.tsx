import { useEffect, useState } from "react";

import { commands, type JourneyStatus } from "@dealphabet/plugin-client";

// Placeholder for gm-overview. Shows the journey status from the backend so
// the command path is exercised end to end.
export function Overview() {
  const [status, setStatus] = useState<JourneyStatus | string>("loading");

  useEffect(() => {
    commands.gmailJourneyStatus().then((result) => {
      setStatus(result.status === "ok" ? result.data : result.error.message);
    });
  }, []);

  return <p>degoogle-gmail: overview ({status})</p>;
}
