import {
  Button,
  Checkbox,
  Icon,
  type IconName,
  InfoList,
  InfoRow,
  NoWrap,
  Pill,
  SectionLabel,
  SelectableRow,
  ListGroup,
  StepNumber,
  Table,
  TableRow,
  TableTick,
  TextLink,
  Tooltip,
} from "@freeorbit/ui-kit";

import galleryStyles from "../Gallery.module.css";
import { nothing, type PieceSamples, states } from "../types.ts";

// Every concept Icon draws, by the type, so a new one fails the typecheck until it is here.
const CONCEPTS: Record<IconName, true> = {
  accounts: true, activity: true, add: true, archive: true, assistant: true, backup: true, calendar: true, catalog: true,
  checkCopy: true, clear: true, company: true, contacts: true, copy: true, dataRequests: true, deadline: true, delete: true,
  done: true, download: true, edit: true, expanded: true, export: true, external: true, failed: true, filters: true,
  finish: true, folder: true, followUp: true, forward: true, history: true, info: true, law: true, mail: true, mailDraft: true,
  move: true, next: true, none: true, palette: true, pause: true, paused: true, play: true, prepare: true,
  print: true, privacy: true, progress: true, provider: true, reorder: true, request: true, residence: true, retire: true,
  retry: true, running: true, search: true, settings: true, setup: true, size: true, skipped: true, storage: true,
  takeout: true, tools: true, update: true, waiting: true, watch: true,
};

export const icon: PieceSamples = {
  piece: "Icon",
  samples: [
    { title: "small, the default", node: <Icon name="mail" /> },
    { title: "medium", node: <Icon name="mail" size="medium" /> },
    { title: "large", node: <Icon name="mail" size="large" /> },
    {
      title: "every concept",
      span: 4,
      box: { display: "flex", flexWrap: "wrap", gap: "var(--space-3)" },
      node: (Object.keys(CONCEPTS) as IconName[]).map((name) => <Icon key={name} name={name} />),
    },
  ],
};

export const smallParts: PieceSamples[] = [
  { piece: "StepNumber", samples: [{ title: "a step's number", node: <StepNumber>2</StepNumber> }] },
  { piece: "SectionLabel", samples: [{ title: "above a group", node: <SectionLabel>Connect to your new mailbox</SectionLabel> }] },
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

const group = (collapsed: boolean) => (
  <ListGroup label="Subscriptions" count={2} collapsed={collapsed} onToggle={nothing}>
    <SelectableRow flat title="Netflix" detail="Receipt mail." trailing={<span>To do</span>} onSelect={nothing} />
    <SelectableRow flat selected title="Spotify" detail="Welcome mail." trailing={<span>Done</span>} onSelect={nothing} />
  </ListGroup>
);

/** A long group for the windowed form's sample: 600 services, the third selected. */
const SERVICES = Array.from({ length: 600 }, (_, n) => `Service ${n + 1}`);

export const listGroup: PieceSamples = {
  piece: "ListGroup",
  samples: [
    { title: "open, with its rows", node: group(false) },
    { title: "collapsed", node: group(true) },
    { title: "head, hover", node: group(true), show: ["button", "hover"] },
    { title: "head, pressed", node: group(true), show: ["button", "hover pressed"] },
    { title: "head, focus", node: group(true), show: ["button", "focus"] },
    { title: "a row inside, focus", node: group(false), show: ['[role="option"]', "focus"] },
    {
      // D-DS-138: the same group, with only the rows in view of its scroll box built.
      title: "windowed, 600 rows in a capped box",
      node: (
        <div className={galleryStyles.capped}>
          <ListGroup
            label="Shopping"
            count={SERVICES.length}
            onToggle={nothing}
            rows={{
              items: SERVICES,
              rowKey: (name) => name,
              estimate: 52,
              renderRow: (name) => (
                <SelectableRow flat selected={name === "Service 3"} title={name} detail="Receipt mail." trailing={<span>To do</span>} onSelect={nothing} />
              ),
            }}
          />
        </div>
      ),
    },
    {
      title: "another head, reordering",
      node: (
        <ListGroup label="Finance" count={1} head={<div>Finance</div>}>
          <SelectableRow flat title="Northbank" onSelect={nothing} />
        </ListGroup>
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
