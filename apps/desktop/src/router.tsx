import {
  createHashHistory,
  createRootRouteWithContext,
  createRoute,
  createRouter,
  lazyRouteComponent,
  Outlet,
  redirect,
} from "@tanstack/react-router";

import { commands, type AppState, type JourneyPlace, type PausedJourney } from "@freeorbit/plugin-client";

import { Catalog } from "./routes/catalog/Catalog.tsx";
import { FirstRun } from "./routes/first-run/FirstRun.tsx";
import { PluginOverview } from "./routes/plugin/PluginOverview.tsx";
import { PluginPart } from "./routes/plugin/PluginPart.tsx";
import { Resume } from "./routes/resume/Resume.tsx";
import { Settings } from "./routes/settings/Settings.tsx";
import { Shell } from "./shell/Shell.tsx";
import { dismissResumeOffer, journeyRoute, launchTarget, resumeDismissed } from "./app/resumeOffer.ts";

export interface RouterContext {
  getState: () => AppState;
  getPlace: () => JourneyPlace | null;
  getPaused: () => PausedJourney[];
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

// APP-02: launch lands on the catalog, unless a journey is waiting (APP-11).
// Settings' "When a move is paused" picks the offer, the journey, or the catalog (APP-11.6).
const homeRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: "/",
  beforeLoad: async ({ context }) => {
    const target = launchTarget(context.getState().launchWhenPaused, context.getPaused(), resumeDismissed());
    if (target.to === "journey") {
      dismissResumeOffer();
      // A journey whose jobs cannot carry on falls back to the offer, once.
      const resumed = await commands.resumeJobs(target.place.pluginId).catch(() => null);
      if (resumed?.status !== "ok") throw redirect({ to: "/resume", replace: true });
      throw redirect({ ...journeyRoute(target.place), replace: true });
    }
    throw redirect({ to: target.to === "offer" ? "/resume" : "/catalog", replace: true });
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

const resumeRoute = createRoute({
  getParentRoute: () => shellRoute,
  path: "/resume",
  beforeLoad: ({ context }) => {
    if (context.getPaused().length === 0) throw redirect({ to: "/catalog", replace: true });
  },
  component: Resume,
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

// The gallery of every piece, in a debug build only (D-DS-111). A production
// build drops the route and the import with it.
const galleryRoutes = import.meta.env.DEV
  ? [
      createRoute({
        getParentRoute: () => rootRoute,
        path: "/gallery/$sheet",
        component: lazyRouteComponent(() => import("./gallery/GalleryScreen.tsx"), "GalleryScreen"),
      }),
    ]
  : [];

const routeTree = rootRoute.addChildren([
  homeRoute,
  firstRunRoute,
  ...galleryRoutes,
  shellRoute.addChildren([catalogRoute, resumeRoute, settingsRoute, pluginRoute, pluginPartRoute]),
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
