import { getRouteApi, Link } from "@tanstack/react-router";

import { findPlugin } from "../plugins.ts";

const route = getRouteApi("/shell/plugins/$pluginId");

export function PluginOverview() {
  const { pluginId } = route.useParams();
  const plugin = findPlugin(pluginId);
  if (!plugin) return <p>No plugin called {pluginId}</p>;

  const Overview = plugin.overview;
  return (
    <>
      <Overview />
      <ul>
        {plugin.parts.map((part) => (
          <li key={part.id}>
            <Link
              to="/plugins/$pluginId/$part"
              params={{ pluginId, part: part.id }}
            >
              {part.label}
            </Link>
          </li>
        ))}
      </ul>
    </>
  );
}
