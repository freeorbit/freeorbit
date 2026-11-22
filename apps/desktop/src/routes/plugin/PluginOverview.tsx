import { getRouteApi } from "@tanstack/react-router";

import { findPlugin } from "../../plugins.ts";
import { NoPlugin } from "./NoPlugin.tsx";

const route = getRouteApi("/shell/plugins/$pluginId");

/** The route that shows a plugin's own overview page. */
export function PluginOverview() {
  const { pluginId } = route.useParams();
  const plugin = findPlugin(pluginId);
  if (!plugin) return <NoPlugin id={pluginId} />;

  const Overview = plugin.overview;
  return <Overview />;
}

