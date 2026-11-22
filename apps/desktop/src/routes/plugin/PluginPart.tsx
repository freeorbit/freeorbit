import { getRouteApi } from "@tanstack/react-router";

import { Placeholder } from "@freeorbit/ui-kit";

import { findPlugin } from "../../plugins.ts";
import { NoPlugin } from "./NoPlugin.tsx";

const route = getRouteApi("/shell/plugins/$pluginId/$part");

/** The route that shows one part of a plugin. */
export function PluginPart() {
  const { pluginId, part: partId } = route.useParams();
  const plugin = findPlugin(pluginId);
  if (!plugin) return <NoPlugin id={pluginId} />;
  const part = plugin.parts.find((item) => item.id === partId);
  if (!part) {
    return (
      <Placeholder state="failed" title={`No part called ${partId}`}>
        Open the plugin from the sidebar to see its parts.
      </Placeholder>
    );
  }

  const Page = part.page;
  return <Page />;
}
