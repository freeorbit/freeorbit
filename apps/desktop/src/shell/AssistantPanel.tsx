import { Fragment, useCallback, useEffect, useRef, useState } from "react";

import {
  commands,
  onOpenAssistant,
  unwrap,
  useAction,
  usePolled,
  type AssistantPanel as PanelState,
  type ChatState,
  type DraftState,
  type ModelTip,
} from "@freeorbit/plugin-client";
import { Button, ErrorLine, Icon, Pill, Reply, Select } from "@freeorbit/ui-kit";

import { useCloudConfirm } from "./CloudConfirm.tsx";
import { modelPlace, whereItGoes } from "./panelNotes.ts";
import { ProposalCard } from "./ProposalCard.tsx";
import styles from "./AssistantPanel.module.css";

const NO_CHAT: ChatState = { lines: [], replying: false, problem: null, topic: null, proposal: null, freshFrom: null };

/** The fixed card for a plugin's suggested model. No model's words reach it. */
function TipCard({
  tip,
  sources,
  busy,
  onDownload,
  onDismiss,
}: {
  tip: ModelTip;
  sources: boolean;
  busy: boolean;
  onDownload: () => void;
  onDismiss: () => void;
}) {
  const { label, sizeLabel, memoryLabel } = tip.model;
  return (
    <div className={styles.tip}>
      <div className={styles.tipTitle}>
        {tip.pluginName} suggests {label}
      </div>
      <p className={styles.tipDetail}>
        {tip.reason} {sizeLabel}, needs {memoryLabel} of memory.
        {sources && " Comes from Hugging Face and GitHub, which see your internet address."}
      </p>
      <div className={styles.row}>
        <Button onClick={onDownload} disabled={busy}>
          <Icon name="download" />
          Download
        </Button>
        <button type="button" className={styles.quiet} onClick={onDismiss}>
          Not now
        </button>
      </div>
    </div>
  );
}

/**
 * A topic that rewrites a plugin's text (DR-20): its fixed warning, then what the
 * user asked and how it went. The new text shows on the plugin's page, not here.
 */
function Rewrite({ chat, draft }: { chat: ChatState; draft: DraftState | null }) {
  const topic = chat.topic;
  if (!topic) return null;
  const asked = draft?.asked;
  return (
    <div className={styles.lines}>
      {topic.warning && <RewriteWarning text={topic.warning} />}
      {asked && <div className={styles.you}>{asked}</div>}
      {draft?.running && <p className={styles.waiting}>Rewording…</p>}
      {asked && !draft?.running && draft?.text && <p className={styles.faint}>{topic.note}</p>}
      <ErrorLine text={draft?.problem ?? null} />
    </div>
  );
}

function RewriteWarning({ text }: { text: string }) {
  return (
    <div className={styles.warning} role="note">
      <div className={styles.tipTitle}>Before you reword it</div>
      <p className={styles.tipDetail}>{text}</p>
    </div>
  );
}

/** The conversation, keeping the latest words in view as they arrive. */
function Conversation({ pluginId, chat }: { pluginId: string; chat: ChatState }) {
  const end = useRef<HTMLDivElement>(null);
  const last = chat.lines.at(-1)?.text.length;
  const proposal = chat.proposal;
  const hasView = Boolean(proposal?.view);
  useEffect(() => {
    end.current?.scrollIntoView({ block: "end" });
  }, [chat.lines.length, last, hasView]);
  const card = proposal && <ProposalCard pluginId={pluginId} proposal={proposal} />;

  return (
    <div className={styles.lines}>
      {chat.lines.map((line, index) => (
        <Fragment key={index}>
          {line.speaker === "you" ? (
            <div className={styles.you}>{line.text}</div>
          ) : (
            <div>{line.text ? <Reply text={line.text} /> : <p className={styles.waiting}>Thinking…</p>}</div>
          )}
          {index + 1 === proposal?.afterLines && card}
          {index + 1 === chat.freshFrom && (
            <p className={styles.fresh}>
              You moved to a cloud model. It starts from here. The messages above are not sent to it.
            </p>
          )}
        </Fragment>
      ))}
      {chat.topic?.note && chat.lines.length > 0 && <p className={styles.faint}>{chat.topic.note}</p>}
      <ErrorLine text={chat.problem} />
      <div ref={end} />
    </div>
  );
}

// gm-ai-panel, gm-ai-instructions, and gm-ai-no-model. APP-29: a helper for the
// plugin that is open, with its instructions shown read only. APP-30: the fixed
// card. APP-31: the model for this plugin. A reply is laid out by the ui-kit's
// Reply, which draws text as text, so it cannot add links, images, or controls. The toggle is in the shell.
export function AssistantPanel({ pluginId }: { pluginId: string | null }) {
  const [panel, setPanel] = useState<PanelState | null>(null);
  const [chat, setChat] = useState<ChatState>(NO_CHAT);
  const [draft, setDraft] = useState<DraftState | null>(null);
  const [question, setQuestion] = useState("");
  const [showInstructions, setShowInstructions] = useState(false);
  const [downloading, setDownloading] = useState(false);
  const { busy, error, setError, run } = useAction();
  const { choose, dialog } = useCloudConfirm(setError);

  const load = useCallback(async () => {
    if (!pluginId) return;
    setPanel(await unwrap(commands.assistantPanel(pluginId)));
  }, [pluginId]);

  useEffect(() => {
    setPanel(null);
    setChat(NO_CHAT);
    setShowInstructions(false);
    load().catch(() => setError("The assistant could not be reached."));
  }, [load, setError]);

  usePolled(() => unwrap(commands.chatState(pluginId ?? "")), (last) => (last?.replying ? 200 : 1500), { onData: setChat }, pluginId !== null);

  // A topic that rewrites follows its draft, as the plugin's page does.
  const rewrites = Boolean(chat.topic?.rewrites);
  usePolled(
    () => unwrap(commands.assistantDraft(pluginId ?? "")),
    (last) => (last?.running ? 300 : 1500),
    { onData: setDraft },
    pluginId !== null && rewrites,
  );

  // A control on the page asked: show its topic now, not at the next poll.
  useEffect(
    () =>
      onOpenAssistant(() => {
        if (pluginId) void unwrap(commands.chatState(pluginId)).then(setChat, () => undefined);
      }),
    [pluginId],
  );

  // A download started here ends with a model to choose.
  usePolled(
    () => unwrap(commands.modelStatus()),
    1000,
    {
      onData: (status) => {
        if (status.download === null || status.download.failed) {
          setDownloading(false);
          void load();
        }
      },
    },
    downloading,
  );

  if (!pluginId) {
    return (
      <aside className={styles.panel} aria-label="Assistant">
        <h2 className={styles.title}>Assistant</h2>
        <p className={styles.note}>Open a plugin to ask its helper.</p>
      </aside>
    );
  }
  const id = pluginId;

  const send = (text: string) =>
    void run(async () => {
      if (rewrites) {
        await unwrap(commands.rewriteAssistantTopic(id, text));
        setQuestion("");
        setDraft(await unwrap(commands.assistantDraft(id)));
        return;
      }
      await unwrap(commands.sendChat(id, text));
      setQuestion("");
      setChat(await unwrap(commands.chatState(id)));
    });

  const download = (modelId: string) =>
    void run(async () => {
      await unwrap(commands.startModelDownload(modelId));
      setDownloading(true);
      await load();
    });

  if (!panel) {
    return (
      <aside className={styles.panel} aria-label="Assistant">
        <h2 className={styles.title}>Assistant</h2>
        <ErrorLine text={error} />
      </aside>
    );
  }
  const noModel = panel.choices.length === 0;
  const dismiss = () => void run(() => unwrap(commands.dismissModelTip(id)).then(load));
  const tip = panel.tip && (
    <TipCard
      tip={panel.tip}
      sources={noModel}
      busy={busy}
      onDownload={() => panel.tip && download(panel.tip.model.id)}
      onDismiss={dismiss}
    />
  );

  return (
    <aside className={styles.panel} aria-label="Assistant">
      <h2 className={styles.title}>Assistant</h2>
      {noModel ? (
        <>
          <p className={styles.note}>
            No model yet, so this helper cannot answer. Everything in {panel.pluginName} still works without it.
          </p>
          {tip}
          {downloading && <p className={styles.note}>Downloading. You can follow it in the status bar.</p>}
          <p className={styles.note}>Or connect Ollama in Settings.</p>
        </>
      ) : (
        <>
          <ModelBar
            panel={panel}
            onPick={(model) =>
              choose(panel.choices.find((choice) => choice.id === model)?.cloud ?? false, () =>
                void run(() => unwrap(commands.setPluginModel(id, model)).then(load)),
              )
            }
          />
          <Instructions
            panel={panel}
            topic={chat.topic}
            shown={showInstructions}
            onToggle={() => setShowInstructions(!showInstructions)}
          />
          {tip}
          {chat.topic && <div className={styles.topic}>About: {chat.topic.label}</div>}
          {rewrites ? <Rewrite chat={chat} draft={draft} /> : <Conversation pluginId={id} chat={chat} />}
          {chat.topic && chat.topic.prompts.length > 0 && (
            <Prompts prompts={chat.topic.prompts} disabled={busy || chat.replying} onSend={send} />
          )}
          <AskForm
            question={question}
            placeholder={chat.topic?.placeholder ?? "Ask about this move"}
            canAsk={rewrites ? !draft?.running : !chat.replying}
            busy={busy}
            onQuestion={setQuestion}
            onSend={send}
          />
          <p className={styles.faint}>{whereItGoes(panel, chat)}</p>
        </>
      )}
      <ErrorLine text={error} />
      {dialog}
    </aside>
  );
}

/** The list of models for this plugin, and where the chosen one runs (APP-31). */
function ModelBar({ panel, onPick }: { panel: PanelState; onPick: (model: string) => void }) {
  return (
    <div className={styles.row}>
      <div className={styles.grow}>
        <Select
          label="Model"
          placeholder="Pick a model"
          value={panel.model ?? ""}
          options={panel.choices.map((choice) => ({ value: choice.id, label: choice.label }))}
          onChange={onPick}
        />
      </div>
      <Pill>{modelPlace(panel)}</Pill>
    </div>
  );
}

/** What the helper is told, shown read only, with what a pressed button added. */
function Instructions({
  panel,
  topic,
  shown,
  onToggle,
}: {
  panel: PanelState;
  topic: ChatState["topic"];
  shown: boolean;
  onToggle: () => void;
}) {
  return (
    <>
      {panel.instructions && (
        <button type="button" className={styles.quiet} onClick={onToggle}>
          {shown ? "Hide what this helper is told" : "What this helper is told"}
        </button>
      )}
      {shown && (
        <div className={styles.instructions}>
          <p>{panel.instructions}</p>
          <p className={styles.faint}>Written by {panel.pluginName}. You can read this here, and not change it.</p>
          {topic && (
            <>
              <p className={styles.topicContext}>{topic.context}</p>
              <p className={styles.faint}>Added from the screen by the button you pressed.</p>
            </>
          )}
        </div>
      )}
    </>
  );
}

/** The suggested questions for the topic. Pressing one sends it. */
function Prompts({
  prompts,
  disabled,
  onSend,
}: {
  prompts: string[];
  disabled: boolean;
  onSend: (text: string) => void;
}) {
  return (
    <div className={styles.prompts}>
      <div className={styles.topic}>Suggested</div>
      {prompts.map((prompt) => (
        <button key={prompt} type="button" className={styles.prompt} disabled={disabled} onClick={() => onSend(prompt)}>
          {prompt}
        </button>
      ))}
    </div>
  );
}

/** The question box. A question waits until the model has finished the last reply. */
function AskForm({
  question,
  placeholder,
  canAsk,
  busy,
  onQuestion,
  onSend,
}: {
  question: string;
  placeholder: string;
  canAsk: boolean;
  busy: boolean;
  onQuestion: (question: string) => void;
  onSend: (text: string) => void;
}) {
  return (
    <form
      className={styles.ask}
      onSubmit={(event) => {
        event.preventDefault();
        if (question.trim() && canAsk) onSend(question);
      }}
    >
      <input
        className={styles.input}
        aria-label="Ask the assistant"
        placeholder={placeholder}
        value={question}
        onChange={(event) => onQuestion(event.target.value)}
      />
      <Button type="submit" disabled={busy || !canAsk || !question.trim()}>
        Ask
      </Button>
    </form>
  );
}
