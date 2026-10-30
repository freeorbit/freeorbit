// Noto Sans, the KDE font, bundled so every system draws the same text
// (docs/design/design-system.md, "Type"). The browser loads only the subsets a page uses.
import "@fontsource/noto-sans/400.css";
import "@fontsource/noto-sans/600.css";
import "@dealphabet/ui-kit/tokens.css";

import { RouterProvider } from "@tanstack/react-router";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { AppStateProvider, useAppState } from "./appState.tsx";
import { ErrorBoundary } from "./ErrorBoundary.tsx";
import { DataFolderGate } from "./routes/FolderMissing.tsx";
import { router } from "./router.tsx";

function App() {
  const { getState, getPlace } = useAppState();
  return <RouterProvider router={router} context={{ getState, getPlace }} />;
}

const root = document.getElementById("root");
if (!root) throw new Error("index.html is missing #root");

createRoot(root).render(
  <StrictMode>
    <ErrorBoundary>
      <DataFolderGate>
        <AppStateProvider>
          <App />
        </AppStateProvider>
      </DataFolderGate>
    </ErrorBoundary>
  </StrictMode>,
);
