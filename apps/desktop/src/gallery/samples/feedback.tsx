import { Button, ConfirmDialog, ConsequenceList, ErrorLine, HelpStrip, Icon, LoadFailed, Pill, Placeholder, Progress, type ProgressTone, RefusedLine, Status, type StatusState } from "@freeorbit/ui-kit";

import { nothing, type PieceSamples, states } from "../types.ts";

const STATUS_WORDS: Record<StatusState, string> = {
  done: "Done",
  progress: "In progress",
  waiting: "Waiting on you",
  failed: "Failed",
  none: "Not started",
  skipped: "Skipped",
};
const STATUS = Object.keys(STATUS_WORDS) as StatusState[];

export const status: PieceSamples = {
  piece: "Status",
  samples: STATUS.map((state) => ({ title: state, node: <Status state={state}>{STATUS_WORDS[state]}</Status> })),
};

export const pill: PieceSamples = {
  piece: "Pill",
  samples: [
    { title: "neutral", node: <Pill>Finance</Pill> },
    { title: "accent", node: <Pill tone="accent">Works without AI</Pill> },
    { title: "danger", node: <Pill tone="danger">Not kept</Pill> },
    { title: "a status tone draws a Status", node: <Pill tone="done">Done</Pill> },
  ],
};

const TONES: ProgressTone[] = ["progress", "done", "done-mid", "done-light", "accent", "muted"];

export const progress: PieceSamples = {
  piece: "Progress",
  samples: [
    ...TONES.map((tone) => ({ title: tone, node: <Progress label="Copying mail" value={0.4} tone={tone} /> })),
    {
      title: "shares of a list",
      node: (
        <Progress
          label="Checklist"
          max={12}
          segments={[
            { value: 2, tone: "done" },
            { value: 1, tone: "done-mid" },
            { value: 1, tone: "done-light" },
            { value: 1, tone: "muted" },
          ]}
        />
      ),
    },
    { title: "busy, how far is not known", node: <Progress label="Reading the archive" busy /> },
    { title: "decorative, its words beside it", node: <Progress label="Percent" decorative value={0.7} /> },
  ],
};

const shownHelp = (
  <HelpStrip title="About this step" hidden={false} onHide={nothing} onShow={nothing}>
    These counts are a snapshot of the archive.
  </HelpStrip>
);

export const helpStrip: PieceSamples = {
  piece: "HelpStrip",
  samples: [
    { title: "shown", span: 2, node: shownHelp },
    { title: "Hide, hover", span: 2, node: shownHelp, show: ["button", "hover"] },
    ...states("hidden", <HelpStrip hidden onHide={nothing} onShow={nothing}>Not shown.</HelpStrip>, "hover pressed"),
    {
      title: "support, with Actions (D-DS-187)",
      span: 2,
      node: (
        <HelpStrip
          icon="support"
          title="Freeorbit is free"
          actions={
            <>
              <Button variant="primary" size="small">
                Support Freeorbit
              </Button>
              <Button variant="quiet" size="small">
                Not now
              </Button>
              <Button variant="text" size="small">
                I already gave
              </Button>
            </>
          }
        >
          No ads, no investors. If it helped you, help keep it going.
        </HelpStrip>
      ),
    },
  ],
};

export const lines: PieceSamples[] = [
  {
    piece: "ErrorLine",
    samples: [{ title: "what went wrong", span: 2, node: <ErrorLine text="The password was refused. Check it, then try again." /> }],
  },
  {
    piece: "RefusedLine",
    samples: [
      {
        title: "a refused value",
        span: 2,
        node: <RefusedLine>This is not a full address. It needs a name, an @, and a domain, such as name@proton.me.</RefusedLine>,
      },
      { title: "one of many rows, not announced", span: 2, node: <RefusedLine announce={false}>Failed. The connection dropped.</RefusedLine> },
    ],
  },
];

const ROOM = { display: "flex", height: 210 } as const;

export const placeholder: PieceSamples = {
  piece: "Placeholder",
  samples: [
    {
      title: "empty",
      box: ROOM,
      node: (
        <Placeholder state="empty" icon="checkCopy" title="No services yet" action={<Button variant="primary">Scan the archive</Button>}>
          Scan your archive to find the services tied to this address.
        </Placeholder>
      ),
    },
    {
      title: "empty, no action",
      box: ROOM,
      node: (
        <Placeholder state="empty" icon="search" title="No service matches">
          Change the search or the category.
        </Placeholder>
      ),
    },
    { title: "loading", box: ROOM, node: <Placeholder state="loading">Reading your archive…</Placeholder> },
    {
      title: "failed, no Try again",
      box: ROOM,
      node: (
        <Placeholder state="failed" title="No plugin called uplinks">
          Pick a plugin in the sidebar, or open the Catalog.
        </Placeholder>
      ),
    },
    {
      title: "failed load, as LoadFailed draws it",
      box: ROOM,
      node: <LoadFailed title="Could not load the move" error="The app could not read its saved data. Restart it and try again." onRetry={nothing} />,
    },
    {
      title: "paused",
      box: ROOM,
      node: (
        <Placeholder state="paused" title="Copy paused" action={<Button variant="primary">Resume</Button>}>
          1,240 of 8,300 messages copied. Nothing is lost.
        </Placeholder>
      ),
    },
  ],
};

// The dialog's overlay covers its box, which stands in for the window.
const WINDOW = { height: 290, transform: "translateZ(0)", overflow: "hidden" } as const;

export const confirmDialog: PieceSamples = {
  piece: "ConfirmDialog",
  samples: [
    {
      title: "danger, the default",
      span: 2,
      box: WINDOW,
      node: (
        <ConfirmDialog title="Delete Uplink's data?" confirmLabel="Delete it" onConfirm={nothing} onCancel={nothing}>
          <p>Your checklist and guides are deleted from this computer.</p>
        </ConfirmDialog>
      ),
    },
    {
      title: "primary, with a head, a tag, and a third action",
      span: 2,
      box: WINDOW,
      node: (
        <ConfirmDialog
          title="Add to the catalog?"
          tone="primary"
          confirmLabel="Add"
          head={<Icon name="catalog" />}
          aside={<Pill tone="accent">Developer build</Pill>}
          extra={{ label: "Export first", onClick: nothing }}
          onConfirm={nothing}
          onCancel={nothing}
        >
          <p>Nothing is committed.</p>
        </ConfirmDialog>
      ),
    },
    {
      title: "busy",
      span: 2,
      box: WINDOW,
      node: (
        <ConfirmDialog title="Uninstall Uplink?" busy confirmLabel="Uninstalling" onConfirm={nothing} onCancel={nothing}>
          <p>Your data is kept.</p>
        </ConfirmDialog>
      ),
    },
    {
      title: "confirm waits, and nothing to cancel",
      span: 2,
      box: WINDOW,
      node: (
        <ConfirmDialog title="Send a list" tone="primary" confirmDisabled cancelLabel={null} confirmLabel="Send" onConfirm={nothing} onCancel={nothing}>
          <p>Tick at least one service.</p>
        </ConfirmDialog>
      ),
    },
  ],
};

// UI-037: what a confirm's action does, in each tone.
export const consequenceList: PieceSamples = {
  piece: "ConsequenceList",
  samples: [
    {
      title: "danger, what goes",
      node: (
        <ConsequenceList tone="danger" label="Deleted from this computer">
          <li>Your checklist and guides</li>
          <li>What Uplink read from your archive</li>
        </ConsequenceList>
      ),
    },
    {
      title: "kept",
      node: (
        <ConsequenceList tone="kept" label="Kept">
          <li>Your data folder, your progress, and your settings</li>
        </ConsequenceList>
      ),
    },
    {
      title: "plain, what happens",
      node: (
        <ConsequenceList tone="plain" label="What happens">
          <li>The app restarts.</li>
        </ConsequenceList>
      ),
    },
  ],
};
