import {
  Checkbox,
  BlockGrid,
  Button,
  GroupBox,
  Inset,
  insetClass,
  ListDetail,
  PageHeader,
  PageTabs,
  type PageTab,
  Panel,
  PartHeader,
  PartLayout,
  type PartStep,
  PaneHandle,
  LIST_LIMITS,
  Pill,
  PinnedFoot,
  Row,
  rowClass,
  Rows,
  rowsClass,
  RowsFoot,
  RowsHead,
  rowsEnd,
  RowText,
  SelectableRow,
  WindowedList,
  WindowedRows,
  SplitPanes,
  Status,
} from "@freeorbit/ui-kit";

import galleryStyles from "../Gallery.module.css";
import { nothing, type PieceSamples } from "../types.ts";

/** A long list for the windowed rows sample. */
const MANY = Array.from({ length: 2000 }, (_, n) => n + 1);

export const boxes: PieceSamples = {
  piece: "Box",
  samples: [
    { title: "panel", node: <Panel>A card on the page.</Panel> },
    { title: "panel, tight", node: <Panel tight>A card with a long form.</Panel> },
    {
      title: "panel, inner, inside a panel",
      node: (
        <Panel>
          <Panel inner>A frame set inside a panel.</Panel>
        </Panel>
      ),
    },
    { title: "inset well", node: <Inset>A note set into a panel.</Inset> },
    { title: "inset well, quiet", node: <Inset quiet>After this step, mail is copied.</Inset> },
    {
      // D-DS-144: the well drawn on the page's own list, as a dialog says what its action does.
      title: "inset well as a list",
      node: (
        <ul className={insetClass(false, galleryStyles.plainList)}>
          <li>Your plugins' data is deleted.</li>
          <li>Your settings stay.</li>
        </ul>
      ),
    },
    {
      // D-DS-140: framed rows drawn on the page's own list: a row as a list item, and one as a label.
      title: "framed rows on a page's own list",
      node: (
        <ul className={`${rowsClass()} ${galleryStyles.plainList}`}>
          <li className={rowClass()}>Netflix</li>
          <li>
            <label className={rowClass()}>
              <Checkbox checked readOnly aria-label="Quillon Bank" /> Quillon Bank
            </label>
          </li>
        </ul>
      ),
    },
    {
      title: "framed rows",
      node: (
        <Rows>
          <Row>Search the web</Row>
          <Row>Read a web page</Row>
        </Rows>
      ),
    },
    {
      // D-DS-146: a tinted head strip and a muted foot strip inside the frame.
      title: "framed rows, a head and a foot strip",
      node: (
        <Rows>
          <RowsHead>
            Services <span className={rowsEnd}>2 found</span>
          </RowsHead>
          <Row>Search the web</Row>
          <Row>Read a web page</Row>
          <RowsFoot>Left out: none</RowsFoot>
        </Rows>
      ),
    },
    {
      // MOD-323: a ul drawn as the frame, its rows near, each a name and a line.
      title: "a list of rows, near, a name and a line",
      node: (
        <ul className={rowsClass()}>
          <li className={rowClass(false, true)}>
            <Checkbox checked onChange={nothing} aria-label="Brightcart" />
            <RowText title="Brightcart" detail="From Uplink, 14 messages" />
          </li>
          <li>
            <label className={rowClass(false, true)}>
              <Checkbox checked={false} onChange={nothing} />
              <RowText title="Northwind Energy" detail="No contact yet" />
            </label>
          </li>
        </ul>
      ),
    },
    {
      // MOD-323: a framed row, near, with a name and a line and its buttons.
      title: "framed rows, near, a name and a line",
      node: (
        <Rows>
          <Row near trail={<Button size="small">Add</Button>}>
            <RowText title="Brightcart" detail="shop@brightcart.example · 14 messages" />
          </Row>
        </Rows>
      ),
    },
    {
      title: "plain rows, compact, with a trail",
      node: (
        <Rows plain>
          <Row compact trail={<Pill>Finance</Pill>}>Chase</Row>
          <Row compact>Wise</Row>
        </Rows>
      ),
    },
    {
      // Gap 46, D-DS-138: the same frame and lines, with only the rows in view built.
      title: "windowed rows, 2,000 in a capped box",
      node: (
        <WindowedRows
          className={galleryStyles.capped}
          items={MANY}
          rowKey={(n) => n}
          estimate={36}
          renderRow={(n) => <Row compact>Contact {n}</Row>}
        />
      ),
    },
    {
      // D-DS-146: the windowed rows with a heading strip that holds the list's controls, and a foot strip.
      title: "windowed rows, a heading and a foot strip",
      node: (
        <WindowedRows
          className={galleryStyles.capped}
          bodyClassName={galleryStyles.scrollBody}
          headTitle
          head={<span>Fetching guides · 5 of 12 done</span>}
          foot="5 more waiting"
          items={MANY}
          rowKey={(n) => n}
          estimate={36}
          renderRow={(n) => <Row compact trail={<span>Found</span>}>Service {n}</Row>}
        />
      ),
    },
    {
      // D-DS-138: a list drawn by the page's own markup, a ul here, with only the rows in view built.
      title: "a bare windowed list, 2,000 rows",
      node: (
        <WindowedList
          as="ul"
          className={`${galleryStyles.bareList} ${galleryStyles.capped}`}
          items={MANY}
          rowKey={(n) => n}
          estimate={30}
          renderRow={(n) => <li>Service {n}</li>}
        />
      ),
    },
    {
      title: "a row open",
      node: (
        <Rows>
          <Row open>Read a web page</Row>
          <Row>Search the web</Row>
        </Rows>
      ),
    },
  ],
};

export const groupBox: PieceSamples = {
  piece: "GroupBox",
  samples: [
    { title: "a title", box: { paddingTop: "var(--space-3)" }, node: <GroupBox title="Storage">38 MB used.</GroupBox> },
    {
      title: "with an icon and a tag",
      box: { paddingTop: "var(--space-3)" },
      node: (
        <GroupBox title="Updates" icon="running" tag={<Pill>Advanced</Pill>}>
          Version 0.1.0
        </GroupBox>
      ),
    },
    {
      title: "accent, with an end",
      span: 2,
      box: { paddingTop: "var(--space-3)" },
      node: (
        <GroupBox title="Move" accent end={<span>Suggested next</span>}>
          Copy your mail.
        </GroupBox>
      ),
    },
  ],
};

// The strip runs out through the page's padding, so its box has that padding.
const PAGE = { padding: "0 var(--page-padding-end) 0 var(--page-padding-start)", overflow: "hidden" } as const;

export const headers: PieceSamples[] = [
  {
    piece: "PageHeader",
    samples: [
      {
        title: "toolbar strip",
        span: 4,
        box: PAGE,
        node: (
          <PageHeader
            path={[{ label: "Uplink", href: "#/plugins/uplink" }, { label: "Accounts" }]}
            title="Accounts"
            status={<Status state="progress">In progress</Status>}
            lead="Change each service's email yourself."
            actions={<Button size="small">Export</Button>}
          />
        ),
      },
      {
        title: "plain, with no path",
        span: 2,
        node: <PageHeader eyebrow="Before you start" title="Your data stays here" lead="Nothing leaves this computer unsaid." />,
      },
    ],
  },
  {
    piece: "PartHeader",
    samples: [
      {
        title: "a part's strip",
        span: 4,
        box: PAGE,
        node: <PartHeader plugin="Uplink" pluginHref="#/plugins/uplink" title="Prepare" pill={<Pill tone="done">Done</Pill>} lead="Bring in your mail." />,
      },
    ],
  },
];

const TABS: PageTab<string>[] = [
  { id: "scan", label: "Scan" },
  { id: "checklist", label: "Checklist", note: "5 of 12" },
];
const pageTabs = <PageTabs label="Accounts" active="checklist" onSelect={nothing} tabs={TABS} />;

export const tabs: PieceSamples = {
  piece: "PageTabs",
  samples: [
    { title: "one open", span: 2, node: pageTabs },
    { title: "with actions", span: 2, node: <PageTabs label="Accounts" active="checklist" onSelect={nothing} tabs={TABS} actions={<Button size="small">Export</Button>} /> },
    { title: "tab, hover", span: 2, node: pageTabs, show: ['[aria-selected="false"]', "hover"] },
    { title: "tab, pressed", span: 2, node: pageTabs, show: ['[aria-selected="false"]', "hover pressed"] },
    { title: "tab, focus", span: 2, node: pageTabs, show: ['[aria-selected="false"]', "focus"] },
  ],
};

const STEPS: PartStep<string>[] = [
  { id: "bring", title: "Bring in your mail", note: "Done. Read-only.", state: "done", icon: "archive" },
  { id: "size", title: "Size of the job", note: "619 messages." },
];
const part = (
  <PartLayout steps={STEPS} open="bring" onOpen={nothing} aside="Nothing brought in yet. Gmail is unchanged.">
    <div>The open step.</div>
  </PartLayout>
);
const PART_ROOM = { display: "flex", flexDirection: "column", height: 270 } as const;
const OTHER_STEP = "button:not([aria-current])";

export const partLayout: PieceSamples = {
  piece: "PartLayout",
  samples: [
    { title: "steps, an aside, and the open step", span: 2, box: PART_ROOM, node: part },
    { title: "step, hover", span: 2, box: PART_ROOM, node: part, show: [OTHER_STEP, "hover"] },
    { title: "step, pressed", span: 2, box: PART_ROOM, node: part, show: [OTHER_STEP, "pressed"] },
    { title: "step, focus", span: 2, box: PART_ROOM, node: part, show: [OTHER_STEP, "focus"] },
  ],
};

const PANES = { display: "flex", flexDirection: "column", height: 170 } as const;
const handle = (
  <PaneHandle label="Resize the list" edge="end" limits={LIST_LIMITS} size={340} room={900} onResize={nothing} onDone={nothing} onReset={nothing} />
);
const HANDLE_ROOM = { display: "flex", height: 60, width: "var(--space-4)" } as const;

export const panes: PieceSamples[] = [
  {
    piece: "ListDetail",
    samples: [
      {
        title: "a list and its item",
        span: 2,
        box: PANES,
        node: (
          <ListDetail
            pane={{ id: "gallery.list", label: "Resize the list" }}
            list={<SelectableRow selected title="Uplink" onSelect={nothing} />}
            detail={<div>The selected item.</div>}
          />
        ),
      },
      {
        title: "a row in the list, focus",
        span: 2,
        box: PANES,
        show: ['[role="option"]', "focus"],
        node: (
          <ListDetail
            pane={{ id: "gallery.list-focus", label: "Resize the focused list" }}
            list={<SelectableRow title="Downlink" onSelect={nothing} />}
            detail={<div>The selected item.</div>}
          />
        ),
      },
      {
        title: "tight, for a long form",
        span: 2,
        box: PANES,
        node: (
          <ListDetail
            tight
            pane={{ id: "gallery.list-tight", label: "Resize the form's list" }}
            list={<SelectableRow selected title="Bright Kettle" onSelect={nothing} />}
            detail={<div>The long form.</div>}
          />
        ),
      },
    ],
  },
  {
    piece: "SplitPanes",
    samples: [
      {
        title: "two panes",
        span: 4,
        node: <SplitPanes pane={{ id: "gallery.split", label: "Resize the first pane" }} start={<Panel inner>First</Panel>} end={<Panel inner>Second</Panel>} />,
      },
    ],
  },
  {
    piece: "PaneHandle",
    samples: [
      { title: "at rest, nothing drawn", box: HANDLE_ROOM, node: handle },
      { title: "hover", box: HANDLE_ROOM, node: handle, show: ["", "hover"] },
      { title: "focus", box: HANDLE_ROOM, node: handle, show: ["", "focus"] },
    ],
  },
];

export const frames: PieceSamples[] = [
  {
    piece: "BlockGrid",
    samples: [
      {
        title: "two by two",
        span: 2,
        node: (
          <BlockGrid>
            <Panel inner>Prepare</Panel>
            <Panel inner>Move</Panel>
            <Panel inner>Accounts</Panel>
            <Panel inner>Finish</Panel>
          </BlockGrid>
        ),
      },
    ],
  },
  {
    piece: "PinnedFoot",
    samples: [
      {
        title: "the foot at the bottom",
        span: 2,
        box: { display: "flex", flexDirection: "column", height: 150 },
        node: (
          <PinnedFoot foot={<Button variant="primary">Continue</Button>}>
            <p>What scrolls above it.</p>
          </PinnedFoot>
        ),
      },
    ],
  },
];
