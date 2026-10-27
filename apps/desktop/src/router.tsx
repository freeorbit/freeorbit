import {
  createHashHistory,
  createRootRoute,
  createRoute,
  createRouter,
} from "@tanstack/react-router";

import { Catalog } from "./routes/Catalog.tsx";
import { FirstRun } from "./routes/FirstRun.tsx";
import { Home } from "./routes/Home.tsx";
import { PluginOverview } from "./routes/PluginOverview.tsx";
import { PluginPart } from "./routes/PluginPart.tsx";
import { Root } from "./routes/Root.tsx";
import { Settings } from "./routes/Settings.tsx";

const rootRoute = createRootRoute({ component: Root });

const homeRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/",
  component: Home,
});

const firstRunRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/first-run",
  component: FirstRun,
});

const catalogRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/catalog",
  component: Catalog,
});

const settingsRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/settings",
  component: Settings,
});

export const pluginRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/plugins/$pluginId",
  component: PluginOverview,
});

export const pluginPartRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/plugins/$pluginId/$part",
  component: PluginPart,
});

const routeTree = rootRoute.addChildren([
  homeRoute,
  firstRunRoute,
  catalogRoute,
  settingsRoute,
  pluginRoute,
  pluginPartRoute,
]);

// Hash history: the packaged app serves one index.html, so a reload on a
// nested path must not ask the asset server for that path.
export const router = createRouter({ routeTree, history: createHashHistory() });

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}
