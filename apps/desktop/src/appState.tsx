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
  unwrap,
  type AppState,
  type PluginSummary_Serialize as PluginSummary,
} from "@dealphabet/plugin-client";

interface Loaded {
  state: AppState;
  plugins: PluginSummary[];
}

interface AppStateValue extends Loaded {
  /** The latest state, readable outside React (the router's guards). */
  getState: () => AppState;
  /** Replace the state with what a command returned. */
  setState: (state: AppState) => void;
  refresh: () => Promise<void>;
}

const Context = createContext<AppStateValue | null>(null);

async function load(): Promise<Loaded> {
  const [state, plugins] = await Promise.all([
    unwrap(commands.appState()),
    unwrap(commands.listPlugins()),
  ]);
  return { state, plugins };
}

/** Loads the app state once at launch. Children render only after it is known. */
export function AppStateProvider({ children }: { children: ReactNode }) {
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [error, setError] = useState<string | null>(null);
  const latest = useRef<AppState | null>(null);

  const refresh = useCallback(async () => {
    try {
      const next = await load();
      latest.current = next.state;
      setLoaded(next);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const setState = useCallback((state: AppState) => {
    latest.current = state;
    setLoaded((current) => (current ? { ...current, state } : current));
  }, []);

  const getState = useCallback(() => {
    if (!latest.current) throw new Error("App state read before it loaded");
    return latest.current;
  }, []);

  if (error) return <p role="alert">Dealphabet could not read its data folder: {error}</p>;
  if (!loaded) {
    return <p style={{ margin: 24, color: "var(--color-text-muted)" }}>Opening Dealphabet…</p>;
  }

  return (
    <Context.Provider value={{ ...loaded, getState, setState, refresh }}>
      {children}
    </Context.Provider>
  );
}

export function useAppState(): AppStateValue {
  const value = useContext(Context);
  if (!value) throw new Error("useAppState is used outside AppStateProvider");
  return value;
}
