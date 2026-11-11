import { getRouteApi } from "@tanstack/react-router";

import { findPlugin } from "../../plugins.ts";

const route = getRouteApi("/shell/plugins/$pluginId/$part");

/** The route that shows one part of a plugin. */
export function PluginPart() {
  const { pluginId, part: partId } = route.useParams();
  const part = findPlugin(pluginId)?.parts.find((item) => item.id === partId);
  if (!part) return <p>No part called {partId}</p>;

  const Page = part.page;
  return <Page />;
}
