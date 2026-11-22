import type { AssistantPanel, ChatState, DraftState } from "@freeorbit/plugin-client";

import {
  About,
  AskForm,
  AssistantPanel as PanelWithNoPlugin,
  Conversation,
  Instructions,
  ModelBar,
  Prompts,
  Rewrite,
  TipCard,
  WhereItGoes,
} from "../../shell/assistant/AssistantPanel.tsx";
import { nothing, type PieceSamples } from "../types.ts";

// The assistant panel's drawn parts, with made-up data (D-DS-112). Nothing here calls a command.

const PANEL: AssistantPanel = {
  pluginName: "Uplink",
  instructions: "You help someone move their email. You never ask for a password.",
  choices: [{ id: "gemma", label: "Gemma 4 E4B", downloaded: true, cloud: false }],
  model: "gemma",
  onThisComputer: true,
  cloud: false,
  server: null,
  encrypted: true,
  tip: null,
};

const TOPIC = {
  label: "the providers on screen",
  placeholder: "Ask about these providers",
  note: "From our provider snapshot, October 2026.",
  prompts: ["Compare Proton Mail and Tuta"],
  context: "Proton Mail, Tuta, and their free plans.",
  warning: "Check the new words before you send them.",
  rewrites: false,
};

const CHAT: ChatState = {
  lines: [
    { speaker: "you", text: "Compare Proton Mail and Tuta" },
    { speaker: "assistant", text: "Both have a free plan. **Tuta** encrypts more of each mail." },
  ],
  replying: false,
  problem: null,
  topic: TOPIC,
  proposal: null,
  freshFrom: null,
};

const DRAFT: DraftState = { running: false, subject: "", asked: "Make it friendlier", text: "Hello there.", problem: null, placeholders: [] };

const PROPOSAL: ChatState["proposal"] = {
  running: false,
  afterLines: 2,
  tools: ["Search the web"],
  toolInUse: true,
  pagesRead: 1,
  gap: "none",
  asking: null,
  unreadable: false,
  view: {
    subject: "Netflix",
    sections: [
      {
        heading: "Change your email",
        text: null,
        steps: ["Open Account."],
        links: [{ label: "Account", before: "https://", host: "netflix.test", after: "/account", marked: false, leftOut: false }],
      },
    ],
    sources: [],
    wording: { save: "Save as my guide", note: "Our guide stays as it was.", replace: null, marked: "Not a domain from your mail" },
  },
};

const ASKING: ChatState["proposal"] = {
  running: false,
  afterLines: 1,
  tools: [],
  toolInUse: false,
  pagesRead: 0,
  gap: "none",
  unreadable: false,
  view: null,
  asking: { label: "Search the web", tool: "search", server: "http://tools.lan:11434/mcp", sending: ["Netflix change email"], dataFrom: "your mail" },
};

export const assistantTalk: PieceSamples = {
  piece: "AssistantPanel",
  samples: [
    { title: "the conversation", span: 2, node: <Conversation pluginId="uplink" chat={CHAT} /> },
    {
      title: "thinking, and a fault",
      node: (
        <Conversation
          pluginId="uplink"
          chat={{ ...CHAT, topic: null, problem: "The model stopped. Ask again.", lines: [{ speaker: "you", text: "Compare them" }, { speaker: "assistant", text: "" }] }}
        />
      ),
    },
    { title: "moved to a cloud model", node: <Conversation pluginId="uplink" chat={{ ...CHAT, topic: null, freshFrom: 1 }} /> },
  ],
};

export const assistantProposal: PieceSamples = {
  piece: "AssistantPanel",
  samples: [
    { title: "a proposal", span: 2, node: <Conversation pluginId="uplink" chat={{ ...CHAT, topic: null, proposal: PROPOSAL }} /> },
    { title: "a proposal, on its way", span: 2, node: <Conversation pluginId="uplink" chat={{ ...CHAT, topic: null, lines: CHAT.lines.slice(0, 1), proposal: { ...ASKING, afterLines: 1, asking: null, running: true } as ChatState["proposal"] }} /> },
    { title: "asking before a tool", span: 2, node: <Conversation pluginId="uplink" chat={{ ...CHAT, topic: null, lines: CHAT.lines.slice(0, 1), proposal: ASKING }} /> },
  ],
};

export const assistantParts: PieceSamples = {
  piece: "AssistantPanel",
  samples: [
    { title: "no plugin open", span: 2, box: { height: 110 }, node: <PanelWithNoPlugin pluginId={null} /> },
    { title: "about the topic", node: <About label={TOPIC.label} /> },
    { title: "where it goes", node: <WhereItGoes panel={PANEL} chat={CHAT} /> },
    { title: "model bar", span: 2, node: <ModelBar panel={PANEL} onPick={nothing} /> },
    { title: "what it is told, hidden", span: 2, node: <Instructions panel={PANEL} topic={TOPIC} shown={false} onToggle={nothing} /> },
    { title: "what it is told, shown", span: 2, node: <Instructions panel={PANEL} topic={TOPIC} shown onToggle={nothing} /> },
  ],
};

export const assistantAsk: PieceSamples = {
  piece: "AssistantPanel",
  samples: [
    {
      title: "a suggested model",
      span: 2,
      node: (
        <TipCard
          tip={{
            pluginName: "Uplink",
            reason: "It reads guides well.",
            model: { id: "gemma", label: "Gemma 4 E4B", sizeLabel: "4.2 GB", memoryLabel: "8 GB" } as NonNullable<AssistantPanel["tip"]>["model"],
          }}
          sources
          busy={false}
          onDownload={nothing}
          onDismiss={nothing}
        />
      ),
    },
    { title: "a rewrite", span: 2, node: <Rewrite chat={CHAT} draft={DRAFT} /> },
    { title: "rewording", span: 2, node: <Rewrite chat={CHAT} draft={{ ...DRAFT, running: true }} /> },
    { title: "suggested questions", span: 2, node: <Prompts prompts={TOPIC.prompts} disabled={false} onSend={nothing} /> },
    { title: "the question box, empty", span: 2, node: <AskForm question="" placeholder="Ask about this" canAsk busy={false} onQuestion={nothing} onSend={nothing} /> },
    { title: "the question box, typed", span: 2, node: <AskForm question="Which is cheaper?" placeholder="Ask about this" canAsk busy={false} onQuestion={nothing} onSend={nothing} /> },
  ],
};
