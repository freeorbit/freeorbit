import { Outlet } from "@tanstack/react-router";

import styles from "./Root.module.css";

// The shell sidebar (app-shell frames) replaces this with its story.
export function Root() {
  return (
    <main className={styles.main}>
      <Outlet />
    </main>
  );
}
