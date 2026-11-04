import appIcon from "../../src-tauri/icons/icon.svg";
import styles from "./AppLogo.module.css";

// The app icon beside the name: the sidebar brand and the screens without the shell.
// One source with the window and installer icons, so they never drift apart.
export function AppLogo({ size }: { size: number }) {
  return <img src={appIcon} width={size} height={size} alt="" aria-hidden className={styles.logo} />;
}
