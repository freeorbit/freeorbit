import type { JourneyPlace, LaunchWhenPaused, PausedJourney } from "@freeorbit/plugin-client";

/** True after Not now or a resume at launch, until the app is opened again. */
let dismissed = false;

export function resumeDismissed(): boolean {
  return dismissed;
}

export function dismissResumeOffer(): void {
  dismissed = true;
}

/** Where launch goes (APP-02, APP-11.6): the catalog, the resume offer, or straight into a journey. */
export type LaunchTarget = { to: "catalog" } | { to: "offer" } | { to: "journey"; place: JourneyPlace };

/**
 * Settings' "When a move is paused" choice (D-APP-092). Resume opens the last
 * used journey with no question, unless its plugin is off or waits on a new
 * line: those still need the offer's Turn on or Review button.
 */
export function launchTarget(choice: LaunchWhenPaused, paused: PausedJourney[], wasDismissed: boolean): LaunchTarget {
  const [first] = paused;
  if (!first || wasDismissed || choice === "catalog") return { to: "catalog" };
  if (choice === "resume" && first.state === "on") return { to: "journey", place: first.place };
  return { to: "offer" };
}

/** The route that opens a journey where it was left: its part, or the plugin's overview. */
export type JourneyRoute =
  | { to: "/plugins/$pluginId/$part"; params: { pluginId: string; part: string } }
  | { to: "/plugins/$pluginId"; params: { pluginId: string } };

export function journeyRoute({ pluginId, part }: JourneyPlace): JourneyRoute {
  return part ? { to: "/plugins/$pluginId/$part", params: { pluginId, part } } : { to: "/plugins/$pluginId", params: { pluginId } };
}

/**
 * Where launch goes once it tried to resume a journey's jobs: the journey, or,
 * when they could not carry on, the offer, once, which shows the plugin's state.
 */
export function afterResume(place: JourneyPlace, resumed: boolean): JourneyRoute | { to: "/resume" } {
  return resumed ? journeyRoute(place) : { to: "/resume" };
}
