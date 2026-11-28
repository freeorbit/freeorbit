// Noto Sans, the KDE font, bundled so every system draws the same text
// (docs/design/design-system.md, "Type"). The browser loads only the subsets a page uses.
import "@fontsource/noto-sans/400.css";
import "@fontsource/noto-sans/600.css";
import "@freeorbit/ui-kit/tokens.css";

import { RouterProvider } from "@tanstack/react-router";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { AppStateProvider, useAppState } from "./app/appState.tsx";
import { ErrorBoundary } from "./app/ErrorBoundary.tsx";
import { DataFolderGate } from "./routes/folder-missing/FolderMissing.tsx";
import { router } from "./router.tsx";
import { WindowButtons } from "./shell/WindowButtons.tsx";

function App() {
  const { getState, getPlace, getPaused } = useAppState();
  return <RouterProvider router={router} context={{ getState, getPlace, getPaused }} />;
}

const root = document.getElementById("root");
if (!root) throw new Error("index.html is missing #root");

createRoot(root).render(
  <StrictMode>
    {/* Over every screen, the data folder's and an error's too, so a window
        with no system frame can always be moved and closed (D-DS-173). */}
    <WindowButtons />
    <ErrorBoundary>
      <DataFolderGate>
        <AppStateProvider>
          <App />
        </AppStateProvider>
      </DataFolderGate>
    </ErrorBoundary>
  </StrictMode>,
);
