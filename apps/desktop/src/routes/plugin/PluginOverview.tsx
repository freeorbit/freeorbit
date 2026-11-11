import { getRouteApi } from "@tanstack/react-router";

import { findPlugin } from "../../plugins.ts";

const route = getRouteApi("/shell/plugins/$pluginId");

/** The route that shows a plugin's own overview page. */
export function PluginOverview() {
  const { pluginId } = route.useParams();
  const plugin = findPlugin(pluginId);
  if (!plugin) return <p>No plugin called {pluginId}</p>;

  const Overview = plugin.overview;
  return <Overview />;
}
