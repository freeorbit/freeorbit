import {
  createHashHistory,
  createRootRouteWithContext,
  createRoute,
  createRouter,
  Outlet,
  redirect,
} from "@tanstack/react-router";

import type { AppState } from "@dealphabet/plugin-client";

import { Catalog } from "./routes/Catalog.tsx";
import { FirstRun } from "./routes/FirstRun.tsx";
import { PluginOverview } from "./routes/PluginOverview.tsx";
import { PluginPart } from "./routes/PluginPart.tsx";
import { Settings } from "./routes/Settings.tsx";
import { Shell } from "./shell/Shell.tsx";

export interface RouterContext {
  getState: () => AppState;
}

// Redirects happen here, before a route loads, never while a component renders.
const rootRoute = createRootRouteWithContext<RouterContext>()({
  beforeLoad: ({ context, location }) => {
    // APP-01: until the promise has been continued past, every route leads to it.
    if (!context.getState().privacyAccepted && location.pathname !== "/first-run") {
      throw redirect({ to: "/first-run", replace: true });
    }
  },
  component: Outlet,
});

// APP-02: launch lands on the catalog. The resume offer (APP-11) is added with
// journey state.
const homeRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/",
  beforeLoad: () => {
    throw redirect({ to: "/catalog", replace: true });
  },
});

// app-privacy is one full screen with no shell.
const firstRunRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/first-run",
  component: FirstRun,
});

const shellRoute = createRoute({
  getParentRoute: () => rootRoute,
  id: "shell",
  component: Shell,
});

const catalogRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: "/catalog",
  component: Catalog,
});

const settingsRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: "/settings",
  component: Settings,
});

const pluginRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: "/plugins/$pluginId",
  component: PluginOverview,
});

const pluginPartRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: "/plugins/$pluginId/$part",
  component: PluginPart,
});

const routeTree = rootRoute.addChildren([
  homeRoute,
  firstRunRoute,
  shellRoute.addChildren([catalogRoute, settingsRoute, pluginRoute, pluginPartRoute]),
]);

// Hash history: the packaged app serves one index.html, so a reload on a
// nested path must not ask the asset server for that path.
export const router = createRouter({
  routeTree,
  history: createHashHistory(),
  context: undefined! as RouterContext,
});

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}
