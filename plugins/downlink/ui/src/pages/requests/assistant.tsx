import { useState } from "react";

import {
  commands,
  errorText,
  openAssistantPanel,
  REPLY_ACTION,
  RIGHTS_ACTION,
  unwrap,
  useAssistantActions,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon } from "@freeorbit/ui-kit";

import { PLUGIN } from "../../plugin.ts";
import { today } from "../../text/today.ts";
import styles from "./Requests.module.css";

// DR-18 to DR-20: the controls that point the assistant panel at a request.
// With the assistant off, no action is offered and none of them shows.

/** The step a rights question is about, as the plugin's topic reads it. */
export type RightsStep = "ask" | "letter" | "send" | "wait" | "follow";

/** A request and the page's day, as the plugin's topics read a subject. */
export function requestSubject(id: number): string {
  return `${id}/${today()}`;
}

/** Point the panel at an action's topic for this request, and open it. */
export async function askAbout(action: string, subject: string): Promise<void> {
  await unwrap(commands.askAssistantAbout(PLUGIN, action, subject, null));
  openAssistantPanel();
}

/** A control that opens the panel on an action, shown only while the action is offered. */
function AssistantButton({ action, subject, label }: { action: string; subject: string; label: string }) {
  const offered = useAssistantActions(PLUGIN).includes(action);
  const [error, setError] = useState<string | null>(null);
  if (!offered) return null;
  return (
    <span className={styles.assistantAsk}>
      <Button
        onClick={() => {
          setError(null);
          askAbout(action, subject).catch((err) => setError(errorText(err)));
        }}
      >
        <Icon name="assistant" />
        {label}
      </Button>
      <ErrorLine text={error} />
    </span>
  );
}

/** "Ask": questions about your rights on the step on screen (DR-19). On its own row under the step's help, or inline in the due box. */
export function RightsAsk({ id, step, inline = false }: { id: number; step: RightsStep; inline?: boolean }) {
  const button = <AssistantButton action={RIGHTS_ACTION} subject={`${id}/${step}/${today()}`} label="Ask" />;
  return inline ? button : <div className={styles.askRow}>{button}</div>;
}

/** "Is it complete?": a reading of a reply against what a full answer contains (DR-18). */
export function ReplyAsk({ id }: { id: number }) {
  return <AssistantButton action={REPLY_ACTION} subject={requestSubject(id)} label="Is it complete?" />;
}
