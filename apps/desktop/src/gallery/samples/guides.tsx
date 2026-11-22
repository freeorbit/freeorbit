import {
  Button,
  Guide,
  type GuideSectionItem,
  GuideNote,
  GuideSources,
  GuideTabs,
  OverviewBlock,
  type OverviewStep,
  Reply,
} from "@freeorbit/ui-kit";

import { nothing, type PieceSamples } from "../types.ts";

const STEPS: GuideSectionItem = {
  heading: "Change your email",
  body: { form: "steps", steps: ["Open Account.", "Choose Edit beside your email."] },
  links: [{ label: "Account settings", address: "https://netflix.test/account" }],
};
const NOTE: GuideSectionItem = {
  heading: "If it was not you",
  body: { form: "paragraph", text: "Tell the service's support." },
  links: [{ label: "Support", address: "http://netflix.test/help" }],
};
const SOURCES = [
  { label: "Change your email", address: "https://netflix.test/help/email" },
  { label: "An old page", address: "http://netflix.test/old" },
];

export const guide: PieceSamples = {
  piece: "Guide",
  samples: [
    {
      title: "steps, a paragraph, and sources",
      span: 2,
      node: (
        <Guide
          sections={[STEPS, NOTE]}
          stepsAction={<Button variant="text" size="small">Check for newer steps</Button>}
          footer={<GuideSources sources={SOURCES} checked="2026-11-02" onOpen={nothing} />}
        />
      ),
    },
    { title: "a section closed", node: <Guide sections={[STEPS]} />, act: [{ click: "button" }] },
    { title: "header, hover", node: <Guide sections={[STEPS]} />, act: [{ click: "button" }], show: ["button", "hover"] },
    { title: "header, pressed", node: <Guide sections={[STEPS]} />, act: [{ click: "button" }], show: ["button", "hover pressed"] },
    { title: "header, focus", node: <Guide sections={[STEPS]} />, act: [{ click: "button" }], show: ["button", "focus"] },
    {
      title: "links drawn another way",
      node: <Guide sections={[STEPS]} renderLink={() => <div>Account settings: netflix.test/account</div>} />,
    },
    { title: "a pasted note", node: <GuideNote note={"Ask support by chat.\nThey answer in a day."} /> },
    { title: "sources, hover", node: <GuideSources sources={SOURCES.slice(0, 1)} onOpen={nothing} />, show: ["button", "hover"] },
    { title: "sources, focus", node: <GuideSources sources={SOURCES.slice(0, 1)} onOpen={nothing} />, show: ["button", "focus"] },
    {
      title: "sources, with an action",
      span: 2,
      node: (
        <GuideSources
          sources={SOURCES.slice(0, 1)}
          dateLabel="Read"
          checked="2026-11-13"
          action={<Button variant="plain" size="small">Flag as wrong</Button>}
          onOpen={nothing}
        />
      ),
    },
  ],
};

const TASKS = [
  { id: "email", label: "Change email", suggested: true },
  { id: "delete", label: "Delete account" },
];
const tabs = <GuideTabs tabs={TASKS} active="email" onSelect={nothing} />;

export const guideTabs: PieceSamples = {
  piece: "GuideTabs",
  samples: [
    {
      title: "in one box, with its guide and Add a task",
      span: 2,
      box: { display: "flex", flexDirection: "column", height: 220 },
      node: (
        <GuideTabs tabs={TASKS} active="email" onSelect={nothing} onAdd={nothing}>
          <Guide sections={[STEPS]} />
        </GuideTabs>
      ),
    },
    { title: "tabs alone", span: 2, node: tabs },
    { title: "tab, hover", span: 2, node: tabs, show: ['[aria-selected="false"]', "hover"] },
    { title: "tab, pressed", span: 2, node: tabs, show: ['[aria-selected="false"]', "hover pressed"] },
    { title: "tab, focus", span: 2, node: tabs, show: ['[aria-selected="false"]', "focus"] },
    { title: "adding a task", span: 2, node: <GuideTabs tabs={TASKS} active="email" onSelect={nothing} onAdd={nothing} />, act: [{ click: "div > button:not([role])" }] },
    { title: "adding, busy", span: 2, node: <GuideTabs tabs={TASKS} active="email" busy onSelect={nothing} onAdd={nothing} /> },
  ],
};

const PART_STEPS: OverviewStep[] = [
  { label: "Where you live", status: "United Kingdom", state: "done" },
  { label: "Companies", status: "4" },
];
const block = (form: { suggested?: boolean; aside?: string }) => (
  <OverviewBlock
    title="Prepare"
    icon="prepare"
    status="In progress"
    state="progress"
    summary="Say where you live, then pick the companies to ask."
    steps={PART_STEPS}
    action={<Button variant={form.suggested ? "primary" : "quiet"}>Open</Button>}
    note="You can change it later."
    {...form}
  />
);
const BLOCK_ROOM = { display: "flex", flexDirection: "column", paddingTop: "var(--space-3)" } as const;

export const overviewBlock: PieceSamples = {
  piece: "OverviewBlock",
  samples: [
    { title: "a part", span: 2, box: BLOCK_ROOM, node: block({}) },
    { title: "suggested next", span: 2, box: BLOCK_ROOM, node: block({ suggested: true }) },
    { title: "with an aside", span: 2, box: BLOCK_ROOM, node: block({ aside: "2 more due later" }) },
  ],
};

const REPLY = [
  "Both have a free plan. **Tuta** encrypts more of each mail.",
  "## Worth checking",
  "- Your own domain\n- How much room you need",
  "1. Open both sites.\n2. Compare the free plans.",
  "| Provider | Storage |\n| --- | --- |\n| Proton | 500 MB |\n| Tuta | 1 GB |",
].join("\n\n");

export const reply: PieceSamples = {
  piece: "Reply",
  samples: [
    { title: "every block", span: 2, node: <Reply text={REPLY} /> },
    { title: "half written", span: 2, node: <Reply text={"Both have a free plan. **Tuta encrypts"} /> },
    { title: "its table, focus", span: 2, node: <Reply text={"| Provider | Storage |\n| --- | --- |\n| Tuta | 1 GB |"} />, show: ['[tabindex="0"]', "focus"] },
  ],
};
