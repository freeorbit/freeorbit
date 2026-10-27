import { Link } from "@tanstack/react-router";
import { useEffect, useState } from "react";

import { commands, type AppInfo } from "@dealphabet/plugin-client";

import { plugins } from "../plugins.ts";

// Development index of the routes. First launch goes to /first-run once APP-01
// is built.
export function Home() {
  const [info, setInfo] = useState<AppInfo | null>(null);

  useEffect(() => {
    commands.appInfo().then(setInfo);
  }, []);

  return (
    <>
      <p>Dealphabet {info ? `${info.version}, data in ${info.dataDir}` : ""}</p>
      <ul>
        <li>
          <Link to="/first-run">First run</Link>
        </li>
        <li>
          <Link to="/catalog">Catalog</Link>
        </li>
        <li>
          <Link to="/settings">Settings</Link>
        </li>
        {plugins.map((plugin) => (
          <li key={plugin.id}>
            <Link to="/plugins/$pluginId" params={{ pluginId: plugin.id }}>
              {plugin.name}
            </Link>
          </li>
        ))}
      </ul>
    </>
  );
}
