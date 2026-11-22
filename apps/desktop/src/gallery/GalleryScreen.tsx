import { useParams } from "@tanstack/react-router";
import { useLayoutEffect, useState } from "react";

import { Gallery } from "./Gallery.tsx";
import { SHEETS } from "./sheets.ts";
import { STILL, withShown } from "./shown.ts";

// The debug app's gallery screen (D-DS-111), one sheet with no shell, for the
// screen review to set beside the same sheet's generated page. A production
// build has no route to it, and holds none of it.

export function GalleryScreen() {
  const { sheet: id } = useParams({ strict: false }) as { sheet?: string };
  const [styled, setStyled] = useState(false);
  useLayoutEffect(() => {
    // A copy of the app's styles whose state rules also match data-show.
    const drawn = document.createElement("style");
    drawn.textContent = `${[...document.querySelectorAll("style")].map((style) => withShown(style.textContent ?? "")).join("\n")}\n${STILL}`;
    document.head.append(drawn);
    setStyled(true);
    return () => drawn.remove();
  }, []);
  if (!styled) return null;
  return <Gallery key={id} sheets={SHEETS.filter((sheet) => sheet.id === id)} />;
}
