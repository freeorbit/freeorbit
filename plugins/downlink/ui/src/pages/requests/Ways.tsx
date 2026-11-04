import { useState, type ReactNode } from "react";

import {
  commands,
  openMailDraft,
  openWebAddress,
  pickSaveTarget,
  type RequestView,
  type SentBy,
  unwrap,
  useAction,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine } from "@freeorbit/ui-kit";

import { today } from "../today.ts";
import { draftSubject, mailDraft } from "./mailDraft.ts";
import { WAY_LABEL } from "./sendLines.ts";
import styles from "./Requests.module.css";

/** One way the company takes requests, with its buttons. */
function WayRow({ way, detail, children }: { way: SentBy; detail: string; children: ReactNode }) {
  return (
    <li className={styles.way}>
      <span className={styles.grow}>
        <span className={styles.choiceTitle}>{WAY_LABEL[way]}</span>
        <span className={styles.detail}>{detail}</span>
      </span>
      {children}
    </li>
  );
}

/** The ways the company takes requests: copy, a mail draft, the web form, or a saved letter (DR-08). */
export function Ways({ view, onUsed }: { view: RequestView; onUsed: (way: SentBy) => void }) {
  const [note, setNote] = useState<string | null>(null);
  const { busy, error, run } = useAction();
  const { email, form, postal } = view.company.contact;
  const name = view.company.name;

  async function copy(way: SentBy) {
    onUsed(way);
    await run(async () => {
      await navigator.clipboard.writeText(view.letter);
      setNote("The letter is copied.");
    });
  }

  async function draft(to: string) {
    onUsed("email");
    await run(async () => {
      const asked = view.choices.filter((choice) => view.rights.includes(choice.id)).map((choice) => choice.label);
      const { address, bodyLeftOut } = mailDraft(to, draftSubject(asked), view.letter);
      if (bodyLeftOut) await navigator.clipboard.writeText(view.letter);
      await openMailDraft(address);
      setNote(
        bodyLeftOut
          ? "The letter is too long for a mail draft, so the draft has the subject only. The letter is copied: paste it in."
          : "The draft is open in your mail app. Nothing is sent until you send it there.",
      );
    });
  }

  async function save() {
    onUsed("post");
    await run(async () => {
      const path = await pickSaveTarget({
        title: "Save the letter",
        defaultPath: `Letter to ${name}.txt`,
        filters: [{ name: "Text", extensions: ["txt"] }],
      });
      if (!path) return;
      await unwrap(commands.downlinkSaveLetter(view.id, path, today()));
      setNote("The letter is saved. Print it and post it yourself.");
    });
  }

  return (
    <>
      <h3 className={styles.question}>How {name} takes requests</h3>
      <ul className={styles.ways}>
        {email && (
          <WayRow way="email" detail={email}>
            <Button disabled={busy} onClick={() => void copy("email")}>
              Copy the letter
            </Button>
            <Button disabled={busy} onClick={() => void draft(email)}>
              Open as a draft
            </Button>
          </WayRow>
        )}
        {form && (
          <WayRow way="form" detail={`${form} · paste the letter into it`}>
            <Button disabled={busy} onClick={() => void copy("form")}>
              Copy the letter
            </Button>
            <Button
              disabled={busy}
              onClick={() => {
                onUsed("form");
                void openWebAddress(form);
              }}
            >
              Open the form
            </Button>
          </WayRow>
        )}
        {postal && (
          <WayRow way="post" detail={postal.replace(/\s*\n\s*/g, ", ")}>
            <Button disabled={busy} onClick={() => void copy("post")}>
              Copy the letter
            </Button>
            <Button disabled={busy} onClick={() => void save()}>
              Save the letter
            </Button>
          </WayRow>
        )}
      </ul>
      {note && (
        <p className={styles.note} role="status">
          {note}
        </p>
      )}
      <ErrorLine text={error} />
    </>
  );
}
