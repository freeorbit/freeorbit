import { useState, type ReactNode } from "react";

import { commands, openMailDraft, openWebAddress, pickSaveTarget, type RequestView, type SentBy, unwrap, useAction, copyText } from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, type IconName, rowClass, rowsClass, SectionLabel } from "@freeorbit/ui-kit";

import { today } from "../../../text/today.ts";
import { blanksIn, blanksLine } from "../letter/letterLines.ts";
import { draftSubject, mailDraft } from "../mailDraft.ts";
import { WAY_LABEL } from "./sendLines.ts";
import styles from "../Requests.module.css";
import stepStyles from "./Send.module.css";
import { safeFileName } from "../../../text/fileName.ts";

const WAY_ICON: Record<SentBy, IconName> = { email: "mail", form: "external", post: "print" };

/** One way the company takes requests, with its buttons. */
function WayRow({ way, detail, children }: { way: SentBy; detail: string; children: ReactNode }) {
  return (
    <li className={`${rowClass()} ${stepStyles.way}`}>
      <span className={stepStyles.wayIcon}>
        <Icon name={WAY_ICON[way]} size="medium" />
      </span>
      <span className={`${styles.grow} ${stepStyles.wayText}`}>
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
      setNote(
        (await copyText(view.letter))
          ? "The letter is copied."
          : "Downlink could not copy the letter. Go back to the letter, select it, and copy it yourself.",
      );
    });
  }

  async function draft(to: string) {
    onUsed("email");
    await run(async () => {
      const asked = view.choices.filter((choice) => view.rights.includes(choice.id)).map((choice) => choice.label);
      const { address, bodyLeftOut } = mailDraft(to, draftSubject(asked), view.letter);
      // The draft opens even when the copy fails, and the page says what to do (E2E-020).
      const copied = bodyLeftOut && (await copyText(view.letter));
      await openMailDraft(address);
      setNote(
        !bodyLeftOut
          ? "The draft is open in your mail app. Nothing is sent until you send it there."
          : copied
            ? "The letter is too long for a mail draft, so the draft has the subject only. The letter is copied: paste it in."
            : "The letter is too long for a mail draft, so the draft has the subject only. Downlink could not copy the letter: go back to it, select it, and copy it yourself.",
      );
    });
  }

  async function save() {
    onUsed("post");
    await run(async () => {
      const path = await pickSaveTarget({
        title: "Save the letter",
        defaultPath: `Letter to ${safeFileName(name)}.txt`,
        filters: [{ name: "Text", extensions: ["txt"] }],
      });
      if (!path) return;
      await unwrap(commands.downlinkSaveLetter(view.id, path, today()));
      setNote("The letter is saved. Print it and post it yourself.");
    });
  }

  // One copy serves every way, so only the first row offers it (dr-requests-send).
  const first = email ? "email" : form ? "form" : "post";
  const copyButton = (way: SentBy) =>
    first === way && (
      <Button size="small" disabled={busy} onClick={() => void copy(way)}>
        <Icon name="copy" />
        Copy the letter
      </Button>
    );

  return (
    <>
      <div className={styles.sectionTop}>
        <SectionLabel>How {name} takes requests</SectionLabel>
      </div>
      {/* A template blank still in the letter is named before it is copied, drafted, or saved (DR-07). */}
      {blanksIn(view.letter, view.blankWords).length > 0 && (
        <p className={styles.note} role="status">
          {blanksLine(blanksIn(view.letter, view.blankWords))}
        </p>
      )}
      <ul className={`${rowsClass()} ${styles.ways}`}>
        {email && (
          <WayRow way="email" detail={email}>
            {copyButton("email")}
            <Button size="small" disabled={busy} onClick={() => void draft(email)}>
              <Icon name="mailDraft" />
              Open as a draft
            </Button>
          </WayRow>
        )}
        {form && (
          <WayRow way="form" detail={`${form} · paste the letter into it`}>
            {copyButton("form")}
            <Button
              size="small"
              disabled={busy}
              onClick={() => {
                onUsed("form");
                void openWebAddress(form);
              }}
            >
              Open the form
              <Icon name="external" />
            </Button>
          </WayRow>
        )}
        {postal && (
          <WayRow way="post" detail={postal.replace(/\s*\n\s*/g, ", ")}>
            {copyButton("post")}
            <Button size="small" disabled={busy} onClick={() => void save()}>
              <Icon name="print" />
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
