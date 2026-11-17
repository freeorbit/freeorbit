import react from "@vitejs/plugin-react";
import { defineConfig, loadEnv } from "vite";

// Tauri expects a fixed port and its own output on the terminal.
export default defineConfig(({ mode }) => ({
  plugins: [react()],
  // Add to shipped catalog (GM-41): on only in `pnpm dev`, which sets
  // FREEORBIT_DEV_CATALOG and the desktop's dev-catalog feature together
  // (D-GM-136). Every other bundle drops the code it guards.
  define: {
    __DEV_CATALOG__: JSON.stringify(loadEnv(mode, ".", "FREEORBIT_").FREEORBIT_DEV_CATALOG === "1"),
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  build: {
    target: "es2022",
  },
}));
