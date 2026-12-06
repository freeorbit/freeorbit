import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";

import {
  commands,
  errorText,
  unwrap,
  type AppState,
  type JourneyPlace,
  type PausedJourney,
  type PluginSummary_Serialize as PluginSummary,
} from "@freeorbit/plugin-client";

import { LoadFailed, Placeholder, useSystemReducedMotion } from "@freeorbit/ui-kit";

import styles from "./appState.module.css";
import { hasSchemes, motionReduced } from "./lookRules.ts";

interface Loaded {
  state: AppState;
  plugins: PluginSummary[];
  place: JourneyPlace | null;
  /** Every journey launch can offer, the last used first (APP-11.4). */
  paused: PausedJourney[];
}

interface AppStateValue extends Loaded {
  /** The latest state, readable outside React (the router's guards). */
  getState: () => AppState;
  /** The journey Resume opens, or null. */
  getPlace: () => JourneyPlace | null;
  /** The journeys launch offers; empty when none (APP-11). */
  getPaused: () => PausedJourney[];
  /** Replace the state with what a command returned. */
  setState: (state: AppState) => void;
  /** Remember a place the page just saved, so the next guard sees it. */
  notePlace: (place: JourneyPlace) => void;
  refresh: () => Promise<void>;
  /** Whether motion is reduced now, from the switch or the system (APP-26.14). */
  reducedMotion: boolean;
}

const Context = createContext<AppStateValue | null>(null);

async function load(): Promise<Loaded> {
  const [state, plugins, place, paused] = await Promise.all([
    unwrap(commands.appState()),
    unwrap(commands.listPlugins()),
    unwrap(commands.journeyPlace()),
    unwrap(commands.pausedJourneys()),
  ]);
  return { state, plugins, place, paused };
}

/** Loads the app state once at launch. Children render only after it is known. */
export function AppStateProvider({ children }: { children: ReactNode }) {
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [error, setError] = useState<string | null>(null);
  const systemReduced = useSystemReducedMotion();
  const latest = useRef<AppState | null>(null);
  const placeRef = useRef<JourneyPlace | null>(null);
  const pausedRef = useRef<PausedJourney[]>([]);

  const refresh = useCallback(async () => {
    try {
      const next = await load();
      latest.current = next.state;
      placeRef.current = next.place;
      pausedRef.current = next.paused;
      setLoaded(next);
    } catch (err) {
      setError(errorText(err));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const setState = useCallback((state: AppState) => {
    latest.current = state;
    setLoaded((current) => (current ? { ...current, state } : current));
  }, []);

  const notePlace = useCallback((place: JourneyPlace) => {
    placeRef.current = place;
    setLoaded((current) => (current ? { ...current, place } : current));
  }, []);

  const getState = useCallback(() => {
    if (!latest.current) throw new Error("App state read before it loaded");
    return latest.current;
  }, []);

  const getPlace = useCallback(() => placeRef.current, []);
  const getPaused = useCallback(() => pausedRef.current, []);

  if (error) {
    const retry = () => {
      setError(null);
      void refresh();
    };
    return (
      <div className={styles.launch}>
        <LoadFailed title="Freeorbit could not read its data folder" error={error} onRetry={retry} />
      </div>
    );
  }
  if (!loaded) {
    return (
      <div className={styles.launch}>
        <Placeholder state="loading">Opening Freeorbit…</Placeholder>
      </div>
    );
  }

  // tokens.css and the looks swap values for each of these (APP-22, APP-26,
  // APP-39). The scheme is Breeze's own, so it is set only while Breeze is on.
  const root = document.documentElement.dataset;
  root.look = loaded.state.look.name;
  root.appearance = loaded.state.appearance;
  root.accent = loaded.state.accent;
  if (hasSchemes(loaded.state.look.name)) root.scheme = loaded.state.look.scheme;
  else delete root.scheme;
  root.density = loaded.state.look.density;
  root.font = loaded.state.look.font;
  root.textSize = loaded.state.look.textSize;
  root.corners = loaded.state.look.corners;
  // Solid panels turns a look's sky and glass off (APP-26.15, D-DS-213).
  root.panels = loaded.state.look.panels;
  // Reduce motion follows the system until it is turned on or off (APP-26.14).
  const reducedMotion = motionReduced(loaded.state.look.motion, systemReduced);
  // A debug build under the test tools holds still (data-still), so screens are shot at rest.
  root.motion = reducedMotion || root.still !== undefined ? "reduce" : "full";

  return (
    <Context.Provider value={{ ...loaded, getState, getPlace, getPaused, setState, notePlace, refresh, reducedMotion }}>
      {children}
    </Context.Provider>
  );
}

/** The app-wide state, from the provider above this component. */
export function useAppState(): AppStateValue {
  const value = useContext(Context);
  if (!value) throw new Error("useAppState is used outside AppStateProvider");
  return value;
}
