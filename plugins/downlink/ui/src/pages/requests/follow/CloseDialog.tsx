import { useEffect, useState } from "react";

import { commands, type CloseOutcome, type DefaultCheck, errorText, type RequestView, unwrap, useAction } from "@freeorbit/plugin-client";
import { ConfirmDialog, ErrorLine, Icon } from "@freeorbit/ui-kit";

import { mediumDate } from "../../companyLines.ts";
import { today } from "../../today.ts";
import requestStyles from "../Requests.module.css";
import styles from "./Follow.module.css";

type Check = "default" | "pick" | "none";

/**
 * "Close the request to X?" (dr-close, DR-14). Done or given up, a note, and,
 * for a deletion closed as done, the day to check again (DR-15).
 */
export function CloseDialog({
  view,
  onClosed,
  onCancel,
}: {
  view: RequestView;
  onClosed: (next: RequestView) => void;
  onCancel: () => void;
}) {
  const [outcome, setOutcome] = useState<CloseOutcome>("done");
  const [note, setNote] = useState("");
  const [check, setCheck] = useState<Check>("default");
  const [suggested, setSuggested] = useState<DefaultCheck | null>(null);
  const [suggestError, setSuggestError] = useState<string | null>(null);
  const [picked, setPicked] = useState("");
  const { busy, error, run } = useAction();
  const name = view.company.name;
  const offersCheck = view.follow.erasure && outcome === "done";

  // The months and the day are the backend's rule (ERR-013).
  useEffect(() => {
    unwrap(commands.downlinkDefaultCheck(today()))
      .then((usual) => {
        setSuggested(usual);
        setPicked(usual.on);
      })
      .catch((err) => setSuggestError(errorText(err)));
  }, []);

  const checkOn = !offersCheck || check === "none" ? null : check === "pick" ? picked || null : (suggested?.on ?? null);
  // Close waits until the check the user chose is known, so a chosen check is never dropped.
  const waiting = offersCheck && check === "default" && !suggested;

  async function close() {
    await run(async () => onClosed(await unwrap(commands.downlinkClose(view.id, outcome, note, checkOn, today()))));
  }

  return (
    <ConfirmDialog
      title={`Close the request to ${name}?`}
      tone="primary"
      busy={busy}
      confirmDisabled={waiting}
      confirmLabel={outcome === "done" ? "Close as done" : "Close as given up"}
      onConfirm={() => void close()}
      onCancel={onCancel}
    >
      <div className={styles.dialogBody}>
        <p className={styles.small}>It leaves the open list and the late list. Its history stays, and you can reopen it.</p>
        <div>
          <div className={requestStyles.label}>How did it end?</div>
          <div className={styles.picks} role="group" aria-label="How did it end?">
            {(["done", "given-up"] as const).map((value) => (
              <button key={value} type="button" className={styles.pick} aria-pressed={outcome === value} onClick={() => setOutcome(value)}>
                {value === "done" ? "Done" : "Given up"}
              </button>
            ))}
          </div>
        </div>
        <textarea
          className={requestStyles.correction}
          aria-label="A note"
          placeholder="A note, if you want one"
          value={note}
          disabled={busy}
          onChange={(event) => setNote(event.target.value)}
        />
        {offersCheck && (
          <div className={styles.checkBox}>
            <span className={styles.checkHead}>
              <Icon name="calendar" size="medium" />
              Check again later
            </span>
            <p className={styles.small}>
              {`This was a deletion. Pick a day to ask ${name} what it still holds. The overview lists it from that day.`}
            </p>
            <div className={styles.checkRow}>
              <span className={styles.seg} role="group" aria-label="Check again later">
                {(
                  [
                    ["default", suggested ? `In ${suggested.months} months` : "The usual day"],
                    ["pick", "Pick a date"],
                    ["none", "No check"],
                  ] as const
                ).map(([value, label]) => (
                  <button key={value} type="button" className={styles.segItem} aria-pressed={check === value} onClick={() => setCheck(value)}>
                    {label}
                  </button>
                ))}
              </span>
              {check === "default" && suggested && <span className={styles.faint}>{mediumDate(suggested.on)}</span>}
              {check === "pick" && (
                <input
                  type="date"
                  aria-label="The day to check again"
                  className={requestStyles.input}
                  min={today()}
                  value={picked}
                  onChange={(event) => setPicked(event.target.value)}
                />
              )}
            </div>
          </div>
        )}
      </div>
      <ErrorLine text={error ?? (offersCheck ? suggestError : null)} />
    </ConfirmDialog>
  );
}
