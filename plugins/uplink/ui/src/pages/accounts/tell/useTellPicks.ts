import { useCallback, useRef, type Dispatch, type SetStateAction } from "react";

import { commands, errorText, unwrap, type Tell } from "@freeorbit/plugin-client";

import { settleRead, withPicks, writtenPicks, type PendingPick } from "./tellParts.ts";

/**
 * Ticks on the Tell list. A tick shows at once and its command answers with
 * nothing; the read its write sets off brings the state, so a tick sends the
 * list once and sets no busy flag across the tab (PERF-063, PERF-066,
 * D-GM-182). Ticks no read has shown yet are laid over each read, so a read
 * that began too early cannot undo one (ERR-088). A failed tick is dropped,
 * its error shown, and the state read again through `retry`, which the tab
 * sets once its read exists, so the row goes back.
 */
export function useTellPicks(setTell: Dispatch<SetStateAction<Tell | null>>, setError: (text: string) => void) {
  const pending = useRef<PendingPick[]>([]);
  const seq = useRef(0);
  const retry = useRef(() => {});

  /** Call as a read starts: the ticks it will have. */
  const readStarts = useCallback(() => writtenPicks(pending.current), []);

  /** A read's state, with the ticks it began too early to have. */
  const settle = useCallback((next: Tell, writtenAtStart: Set<number>) => {
    const settled = settleRead(next, pending.current, writtenAtStart);
    pending.current = settled.pending;
    return settled.tell;
  }, []);

  const pick = useCallback(
    (emails: string[] | null, picked: boolean) => {
      seq.current += 1;
      const entry: PendingPick = { seq: seq.current, emails, picked, written: false };
      pending.current = [...pending.current, entry];
      setTell((current) => current && withPicks(current, emails, picked));
      unwrap(commands.uplinkTellPick(emails ?? [], picked, emails === null)).then(
        () => {
          entry.written = true;
        },
        (err: unknown) => {
          pending.current = pending.current.filter((p) => p !== entry);
          setError(errorText(err));
          retry.current();
        },
      );
    },
    [setTell, setError],
  );

  return { pick, readStarts, settle, retry };
}
