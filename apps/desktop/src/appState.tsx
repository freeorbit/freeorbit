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
  type PluginSummary_Serialize as PluginSummary,
} from "@dealphabet/plugin-client";

interface Loaded {
  state: AppState;
  plugins: PluginSummary[];
  place: JourneyPlace | null;
}

interface AppStateValue extends Loaded {
  /** The latest state, readable outside React (the router's guards). */
  getState: () => AppState;
  /** The journey to offer at launch, or null. */
  getPlace: () => JourneyPlace | null;
  /** Replace the state with what a command returned. */
  setState: (state: AppState) => void;
  /** Remember a place the page just saved, so the next guard sees it. */
  notePlace: (place: JourneyPlace) => void;
  refresh: () => Promise<void>;
}

const Context = createContext<AppStateValue | null>(null);

async function load(): Promise<Loaded> {
  const [state, plugins, place] = await Promise.all([
    unwrap(commands.appState()),
    unwrap(commands.listPlugins()),
    unwrap(commands.journeyPlace()),
  ]);
  return { state, plugins, place };
}

/** Loads the app state once at launch. Children render only after it is known. */
export function AppStateProvider({ children }: { children: ReactNode }) {
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [error, setError] = useState<string | null>(null);
  const latest = useRef<AppState | null>(null);
  const placeRef = useRef<JourneyPlace | null>(null);

  const refresh = useCallback(async () => {
    try {
      const next = await load();
      latest.current = next.state;
      placeRef.current = next.place;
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

  if (error) return <p role="alert">Dealphabet could not read its data folder: {error}</p>;
  if (!loaded) {
    return <p style={{ margin: "var(--space-6)", color: "var(--color-text-muted)" }}>Opening Dealphabet…</p>;
  }

  // tokens.css swaps values for each of these (APP-22, APP-26).
  const root = document.documentElement.dataset;
  root.appearance = loaded.state.appearance;
  root.accent = loaded.state.accent;
  root.scheme = loaded.state.look.scheme;
  root.density = loaded.state.look.density;
  root.font = loaded.state.look.font;
  root.textSize = loaded.state.look.textSize;
  root.corners = loaded.state.look.corners;

  return (
    <Context.Provider value={{ ...loaded, getState, getPlace, setState, notePlace, refresh }}>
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
