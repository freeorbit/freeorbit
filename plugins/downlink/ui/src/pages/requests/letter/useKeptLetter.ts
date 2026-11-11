import { useEffect, useRef, useState } from "react";

import { commands, errorText, type RequestView, unwrap } from "@freeorbit/plugin-client";

import { today } from "../../../text/today.ts";
import { keepLetter } from "./keepLetter.ts";

/**
 * The letter being typed, kept shortly after typing stops, on blur, and when
 * the step is left any way, so nothing typed is lost (E2E-003, MOD-101).
 * `save` throws on a failure; `keep` shows it through `onError` instead.
 */
export function useKeptLetter(view: RequestView, onView: (next: RequestView) => void, onError: (text: string) => void) {
  const [text, setText] = useState(view.letter);
  // The letter as last kept, and as typed now.
  const kept = useRef(view.letter);
  const typed = useRef(text);
  const mounted = useRef(true);
  typed.current = text;

  async function save(next: string) {
    await keepLetter(kept, next, async (letter) => {
      const saved = await unwrap(commands.downlinkSetLetter(view.id, letter, today()));
      if (mounted.current) onView(saved);
    });
  }

  async function keep(next: string) {
    try {
      await save(next);
    } catch (err) {
      if (mounted.current) onError(errorText(err));
    }
  }

  useEffect(() => {
    const wait = setTimeout(() => void keep(text), 500);
    return () => clearTimeout(wait);
  }, [text]);

  // Leaving for another company or step keeps what was typed; the page it leaves for loads its own.
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      void keep(typed.current);
    };
  }, []);

  /** Take a letter the app wrote, such as the template, as the one kept. */
  function replace(letter: string) {
    kept.current = letter;
    setText(letter);
  }

  return { text, setText, save, keep, replace };
}
