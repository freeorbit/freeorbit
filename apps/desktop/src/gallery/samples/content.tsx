import { Button, Checkbox, Icon, ICON_NAMES, InfoList, InfoRow, ListGroup, NoWrap, NumberedStep, NumberedSteps, Pill, Placeholder, ReleaseNotes, Row, rowsEnd, SectionLabel, SelectableRow, StepNumber, SuggestedMark, Table, TableRow, TableTick, TextLink, Tooltip } from "@freeorbit/ui-kit";

import galleryStyles from "../Gallery.module.css";
import { nothing, type PieceSamples, states } from "../types.ts";


export const icon: PieceSamples = {
  piece: "Icon",
  samples: [
    { title: "small, the default", node: <Icon name="mail" /> },
    { title: "medium", node: <Icon name="mail" size="medium" /> },
    { title: "large", node: <Icon name="mail" size="large" /> },
    { title: "tone done", node: <Icon name="done" tone="done" /> },
    { title: "tone waiting", node: <Icon name="waiting" tone="waiting" /> },
    { title: "tone failed", node: <Icon name="delete" tone="failed" /> },
    { title: "tone muted", node: <Icon name="none" tone="muted" /> },
    { title: "a mark, with a label", node: <Icon name="guideOurs" tone="done" label="Our guide" /> },
    { title: "turning, while a job runs", node: <Icon name="running" turning /> },
    {
      title: "every concept",
      span: 4,
      box: { display: "flex", flexWrap: "wrap", gap: "var(--space-3)" },
      node: ICON_NAMES.map((name) => <Icon key={name} name={name} />),
    },
  ],
};

export const smallParts: PieceSamples[] = [
  {
    piece: "SuggestedMark",
    samples: [
      { title: "alone, as on a task tab", node: <SuggestedMark /> },
      { title: "with words", node: <SuggestedMark>Suggested first</SuggestedMark> },
    ],
  },
  { piece: "StepNumber", samples: [{ title: "a step's number", node: <StepNumber>2</StepNumber> }] },
  { piece: "SectionLabel", samples: [{ title: "above a group", node: <SectionLabel>Connect to your new mailbox</SectionLabel> }, { title: "flush, in a row", node: <SectionLabel as="span" flush>Who to tell</SectionLabel> }, { title: "flush, in a list of facts", node: <dl><SectionLabel as="dt" flush>Storage</SectionLabel><dd>15 GB free</dd></dl> }] },
  {
    piece: "NoWrap",
    samples: [
      {
        title: "a date stays on one line",
        node: (
          <p>
            The company has until the deadline the law gives it, <NoWrap>18 Oct 2026</NoWrap>.
          </p>
        ),
      },
    ],
  },
];

export const link: PieceSamples = {
  piece: "Link",
  samples: [
    ...states("quiet", <TextLink href="#/plugins/uplink">Uplink</TextLink>, "hover pressed"),
    ...states("accent", <TextLink tone="accent" href="#/settings">Settings</TextLink>, "hover pressed"),
  ],
};

const tip = (place: "above" | "below") => (
  <Tooltip text="Clear the search" place={place}>
    <Button size="square" aria-label="Clear the search">
      <Icon name="clear" />
    </Button>
  </Tooltip>
);

export const tooltip: PieceSamples = {
  piece: "Tooltip",
  samples: [
    { title: "at rest", node: tip("above") },
    { title: "shown above, on hover", node: tip("above"), show: ["", "hover"], box: { paddingTop: "var(--space-7)" } },
    { title: "shown above, on focus", node: tip("above"), show: ["", "focus"], box: { paddingTop: "var(--space-7)" } },
    { title: "shown below", node: tip("below"), show: ["", "hover"], box: { paddingBottom: "var(--space-7)" } },
  ],
};

const cardRow = <SelectableRow title="Uplink" detail="Move your email, for Gmail." onSelect={nothing} />;
const flatRow = <SelectableRow flat title="Netflix" detail="Receipt mail." trailing={<span>To do</span>} onSelect={nothing} />;

export const selectableRow: PieceSamples = {
  piece: "SelectableRow",
  samples: [
    ...states("card row", cardRow),
    { title: "card row, selected", node: <SelectableRow selected title="Uplink" detail="Move your email, for Gmail." onSelect={nothing} /> },
    { title: "card row, selected, focus", node: <SelectableRow selected title="Uplink" detail="Move your email, for Gmail." onSelect={nothing} />, show: ["", "focus"] },
    {
      title: "card row, icon and tag",
      span: 2,
      node: <SelectableRow leading={<Icon name="mail" size="medium" />} title="Uplink" detail="Move your email." trailing={<Pill>Installed</Pill>} onSelect={nothing} />,
    },
    ...states("flat row", flatRow),
    { title: "flat row, selected", node: <SelectableRow flat selected title="Netflix" detail="Receipt mail." trailing={<span>To do</span>} onSelect={nothing} /> },
  ],
};

type Service = { name: string; detail: string; status: string };

const SUBSCRIPTIONS: Service[] = [
  { name: "Netflix", detail: "Receipt mail.", status: "To do" },
  { name: "Spotify", detail: "Welcome mail.", status: "Done" },
];
const FINANCE: Service[] = [{ name: "Northbank", detail: "Statement mail.", status: "To do" }];

/** Two groups in one frame, Spotify selected; `closed` names the groups shut. */
const group = (closed: string[], indent = true) => (
  <ListGroup
    role="listbox"
    aria-label="Services"
    indent={indent}
    collapsed={new Set(closed)}
    onToggleGroup={nothing}
    groups={[
      { id: "finance", label: "Finance", count: FINANCE.length, items: FINANCE },
      { id: "subscriptions", label: "Subscriptions", count: SUBSCRIPTIONS.length, items: SUBSCRIPTIONS },
    ]}
    rowKey={(row) => row.name}
    estimate={44}
    renderRow={(row) => (
      <SelectableRow flat selected={row.name === "Spotify"} title={row.name} detail={row.detail} trailing={<span>{row.status}</span>} onSelect={nothing} />
    )}
  />
);

/** A long list for the windowed sample: 600 services in six groups, the third selected (PERF-079). */
const SERVICES = Array.from({ length: 600 }, (_, n) => ({ name: `Service ${n + 1}`, detail: "Receipt mail.", status: "To do" }));

export const listGroup: PieceSamples = {
  piece: "ListGroup",
  samples: [
    { title: "open, with its rows", node: group([]) },
    { title: "a group closed", node: group(["finance"]) },
    { title: "head, focus", node: group(["finance"]), show: ["button", "focus"] },
    { title: "a row inside, focus", node: group([]), show: ['[role="option"]', "focus"] },
    {
      title: "head and foot strips, a tick on each head",
      span: 2,
      node: (
        <ListGroup
          indent
          head={
            <>
              <Button variant="text" size="small" onClick={nothing}>
                Tick all
              </Button>
              <span className={rowsEnd}>Estimates are per service</span>
            </>
          }
          foot={<span>3 services ticked</span>}
          onToggleGroup={nothing}
          groups={[
            { id: "finance", label: "Finance", head: <Checkbox checked readOnly>Finance · 1 of 1 ticked</Checkbox>, items: FINANCE },
            { id: "subscriptions", label: "Subscriptions", head: <Checkbox checked readOnly>Subscriptions · 2 of 2 ticked</Checkbox>, items: SUBSCRIPTIONS },
          ]}
          rowKey={(row) => row.name}
          estimate={44}
          renderRow={(row) => <Row trail={<span>{row.status}</span>}>{row.name}</Row>}
        />
      ),
    },
    {
      // D-DS-138, PERF-079: the heads and rows are one list, and only those in view of the scroll box are built.
      title: "windowed, 600 rows in a capped box",
      node: (
        <div className={galleryStyles.capped}>
          <ListGroup
            indent
            onToggleGroup={nothing}
            groups={Array.from({ length: 6 }, (_, n) => ({
              id: `group-${n}`,
              label: `Group ${n + 1}`,
              count: 100,
              items: SERVICES.slice(n * 100, n * 100 + 100),
            }))}
            rowKey={(row) => row.name}
            estimate={44}
            renderRow={(row) => (
              <SelectableRow flat selected={row.name === "Service 3"} title={row.name} detail={row.detail} trailing={<span>{row.status}</span>} onSelect={nothing} />
            )}
          />
        </div>
      ),
    },
    {
      title: "nothing to list, a placeholder in the frame",
      node: (
        <ListGroup
          head={<span>Tick all</span>}
          groups={[]}
          rowKey={(row: Service) => row.name}
          estimate={44}
          renderRow={(row) => <Row>{row.name}</Row>}
          empty={
            <Placeholder state="empty" icon="search" title="No service matches">
              Change the search.
            </Placeholder>
          }
        />
      ),
    },
    {
      title: "heads with arrows, reordering",
      node: (
        <ListGroup
          groups={[{ id: "finance", label: "Finance", head: <span>Finance ↑ ↓</span>, items: FINANCE }]}
          rowKey={(row) => row.name}
          estimate={44}
          renderRow={(row) => <SelectableRow flat title={row.name} onSelect={nothing} />}
        />
      ),
    },
  ],
};

export const infoList: PieceSamples = {
  piece: "InfoList",
  samples: [
    {
      title: "cards",
      span: 2,
      node: (
        <InfoList label="What it will use">
          <InfoRow title="Your new mailbox" detail="The plugin can add and change what this account holds." trailing="Can change" />
          <InfoRow title="A Takeout archive" />
        </InfoList>
      ),
    },
    {
      title: "joined rows",
      span: 2,
      node: (
        <InfoList variant="joined" label="What it will use">
          <InfoRow title="Your new mailbox" detail="The plugin can add and change what this account holds." trailing="Can change" />
          <InfoRow title="A Takeout archive" detail="Read-only." trailing="Read-only" />
        </InfoList>
      ),
    },
  ],
};

const counts = (
  <>
    <thead>
      <tr>
        <th>Folder</th>
        <th>Messages</th>
      </tr>
    </thead>
    <tbody>
      <TableRow>
        <td>Inbox</td>
        <td>8,201</td>
      </TableRow>
      <TableRow muted>
        <td>Contacts</td>
        <td>Not counted</td>
      </TableRow>
    </tbody>
  </>
);

const ticked = (
  <>
    <thead>
      <tr>
        <TableTick head />
        <th>Folder</th>
        <th>Messages</th>
      </tr>
    </thead>
    <tbody>
      <TableRow>
        <TableTick>
          <Checkbox checked readOnly aria-label="Inbox" />
        </TableTick>
        <td>Inbox</td>
        <td>8,201</td>
      </TableRow>
      <TableRow muted>
        <TableTick>
          <Checkbox checked={false} readOnly aria-label="Spam" />
        </TableTick>
        <td>Spam</td>
        <td>Left out</td>
      </TableRow>
    </tbody>
  </>
);

// CH-91: an update's notes, short and scrolling.
const LONG_NOTES = `A calmer look, and faster scans.

### New
- **Uplink:** Watch a folder for a new Takeout.
  It keeps watching after the computer sleeps.
- Solid panels, in Settings under Appearance.

### Changed
- The Move step names each folder before it copies it.
- Check now says when it last checked.

### Fixed
- The window keeps its size after a restart.
- In a narrow window, the catalog's list shows whole.

### Known issues
- A Takeout made in another language is read as having no mail.`;

export const releaseNotes: PieceSamples = {
  piece: "ReleaseNotes",
  samples: [
    { title: "short", span: 2, node: <ReleaseNotes notes={"A smaller fix.\n\n### Fixed\n- The window keeps its size."} /> },
    { title: "long, scrolling", span: 2, node: <ReleaseNotes notes={LONG_NOTES} /> },
    { title: "no markup, as older feeds sent it", span: 2, node: <ReleaseNotes notes="Faster scans, and a clearer Move step." /> },
  ],
};

export const table: PieceSamples = {
  piece: "Table",
  samples: [
    { title: "default", node: <Table>{counts}</Table> },
    { title: "small", node: <Table small>{counts}</Table> },
    { title: "ticked", node: <Table>{ticked}</Table> },
    { title: "no column names the row", node: <Table named={false}>{counts}</Table> },
    {
      title: "fixed columns, a long name cut",
      node: (
        <Table fixed>
          <colgroup>
            <col />
            <col className={galleryStyles.sizeCol} />
          </colgroup>
          <thead>
            <tr>
              <th>File</th>
              <th>Size</th>
            </tr>
          </thead>
          <tbody>
            <TableRow>
              <td>
                <span className={galleryStyles.cut}>takeout-20261019T081234Z-1-001.zip</span>
              </td>
              <td>2.0 GB</td>
            </TableRow>
          </tbody>
        </Table>
      ),
    },
    { title: "a wide one, focus", node: <Table tabIndex={0}>{counts}</Table>, show: ["", "focus"] },
  ],
};

// MOD-306: steps to follow, each with its number.
export const numberedSteps: PieceSamples = {
  piece: "NumberedSteps",
  samples: [
    {
      title: "steps, each with what it holds",
      node: (
        <NumberedSteps>
          <NumberedStep number={1}>
            <p>Open the signup page in your browser.</p>
            <Button size="small">Open the signup page</Button>
          </NumberedStep>
          <NumberedStep number={2}>
            <p>Come back here once your mailbox is made.</p>
          </NumberedStep>
        </NumberedSteps>
      ),
    },
    {
      title: "inline, a step's buttons and hint in a line",
      node: (
        <NumberedSteps>
          <NumberedStep number={1} inline>
            <Button size="small">Copy the addresses</Button>
            <span>paste them into Bcc</span>
          </NumberedStep>
        </NumberedSteps>
      ),
    },
  ],
};
