import { Checkbox, Menu, OptionCard, Radio, Segmented, Select, Switch } from "@freeorbit/ui-kit";

import { nothing, type PieceSamples, type Sample, states } from "../types.ts";

const STATUSES = [
  { value: "todo", label: "To do" },
  { value: "done", label: "Done" },
  { value: "skipped", label: "Skipped" },
];
const COUNTRIES = [
  { value: "de", label: "Germany", group: "European Union" },
  { value: "fr", label: "France", group: "European Union" },
  { value: "gb", label: "United Kingdom", group: "Elsewhere" },
];

const status = (label: string) => <Select label={label} value="todo" options={STATUSES} onChange={nothing} />;

export const select: PieceSamples = {
  piece: "Select",
  samples: [
    ...states("closed", status("Status"), "pressed", "button"),
    { title: "nothing picked", node: <Select label="Category" value="" placeholder="Pick a category" options={STATUSES} onChange={nothing} /> },
    { title: "refused", node: <Select label="Country" invalid value="" options={STATUSES} onChange={nothing} /> },
    { title: "disabled", node: <Select label="Theme" disabled value="todo" options={STATUSES} onChange={nothing} /> },
    { title: "small", node: <Select label="Model" look="small" value="" placeholder="Pick a model" options={STATUSES} onChange={nothing} /> },
    { title: "wide, filling its row", span: 2, node: <Select label="Model" wide value="" placeholder="Pick a model" options={STATUSES} onChange={nothing} /> },
    ...states("text", <Select label="Move to" look="text" value="todo" shows="Change category" options={STATUSES} onChange={nothing} />, "hover pressed", "button"),
  ],
};

export const selectOpen: PieceSamples = {
  piece: "Select",
  samples: [
    { title: "open", node: status("Open status"), act: [{ click: "button" }], box: { height: 170 } },
    { title: "open, an item pressed", node: status("Pressed status"), act: [{ click: "button" }], box: { height: 170 }, show: ['[aria-selected="false"]', "pressed"] },
    {
      title: "open, with a search and groups",
      span: 2,
      node: <Select label="Where you live" value="gb" search="Search countries" options={COUNTRIES} onChange={nothing} />,
      act: [{ click: "button" }],
      box: { height: 260 },
    },
    {
      title: "open, searched past the one picked",
      node: <Select label="Where they are" value="gb" search="Search each country" options={COUNTRIES} onChange={nothing} />,
      act: [{ click: "button" }, { type: ["input", "e"] }],
      box: { height: 260 },
    },
    {
      title: "open, nothing matches",
      node: <Select label="Find a country" value="gb" search="Search all countries" options={[]} onChange={nothing} />,
      act: [{ click: "button" }],
      box: { height: 170 },
    },
  ],
};

export const menu: PieceSamples = {
  piece: "Menu",
  samples: [{ title: "the raised box", node: <Menu>What a control opens under itself.</Menu>, box: { marginBottom: "var(--space-7)" } }],
};

const tick = <Checkbox checked={false} onChange={nothing}>Ada Brennan</Checkbox>;
const ticked = <Checkbox checked onChange={nothing}>Ada Brennan</Checkbox>;
const radio = <Radio checked={false} onChange={nothing}>A Takeout archive</Radio>;

export const tickAndRadio: PieceSamples = {
  piece: "Choice",
  samples: [
    ...states("tick box, off", tick, "pressed", "", "input"),
    { title: "tick box, on", node: ticked },
    { title: "tick box, on, focus", node: ticked, show: ["input", "focus"] },
    { title: "tick box, partly on", node: <Checkbox mixed checked={false} onChange={nothing}>Finance</Checkbox> },
    { title: "tick box, refused", node: <Checkbox aria-invalid checked={false} onChange={nothing}>I have read it</Checkbox> },
    { title: "tick box, disabled", node: <Checkbox disabled checked={false} onChange={nothing}>Ada Brennan</Checkbox> },
    { title: "tick box, on, disabled", node: <Checkbox disabled checked onChange={nothing}>Ada Brennan</Checkbox> },
    { title: "tick box, partly on, disabled", node: <Checkbox disabled mixed checked={false} onChange={nothing}>Finance</Checkbox> },
    { title: "tick box, no words, disabled", node: <Checkbox aria-label="Tick this service" disabled checked={false} onChange={nothing} /> },
    { title: "tick box, no words", node: <Checkbox aria-label="Tick every service" checked={false} onChange={nothing} /> },
    ...states("radio, off", radio, "pressed", "", "input"),
    { title: "radio, on", node: <Radio checked onChange={nothing}>Gmail over IMAP</Radio> },
    { title: "radio, refused", node: <Radio aria-invalid checked={false} onChange={nothing}>A Takeout archive</Radio> },
    { title: "radio, disabled", node: <Radio disabled checked={false} onChange={nothing}>A Takeout archive</Radio> },
    { title: "radio, on, disabled", node: <Radio disabled checked onChange={nothing}>Gmail over IMAP</Radio> },
    { title: "radio, no words", node: <Radio aria-label="Proton Mail" checked={false} onChange={nothing} /> },
  ],
};

const card = (name: string, checked: boolean, disabled = false) => (
  <OptionCard name={name} value="proton" checked={checked} disabled={disabled} title="Proton Mail" detail="Privacy" onPick={nothing} />
);

const cardSamples: Sample[] = [
  { title: "option card", node: card("card-rest", false) },
  { title: "option card, hover", node: card("card-hover", false), show: ["", "hover"] },
  { title: "option card, pressed", node: card("card-pressed", false), show: ["", "pressed"] },
  { title: "option card, focus", node: card("card-focus", false), show: ["input", "focus"] },
  { title: "option card, picked", node: card("card-picked", true) },
  { title: "option card, disabled", node: card("card-off", false, true) },
  {
    title: "option card, with a body",
    span: 2,
    node: (
      <OptionCard name="card-body" value="tuta" checked title="Tuta" detail="Encrypted" onPick={nothing}>
        German company. No ads.
      </OptionCard>
    ),
  },
  {
    // UI-048: no frame until picked, then the accent line with no tint.
    title: "option card, quiet",
    span: 2,
    node: (
      <OptionCard name="card-quiet-off" value="delete" checked={false} quiet title="Delete Gmail" onPick={nothing}>
        Google deletes the mailbox.
      </OptionCard>
    ),
  },
  {
    title: "option card, quiet, picked",
    span: 2,
    node: (
      <OptionCard name="card-quiet" value="dormant" checked quiet title="Keep Gmail dormant" onPick={nothing}>
        Nothing changes in Gmail.
      </OptionCard>
    ),
  },
];

const THEMES = [
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];
const joined = <Segmented label="Theme" value="dark" options={THEMES} onChange={nothing} />;

export const cardAndJoined: PieceSamples = {
  piece: "Choice",
  samples: [
    ...cardSamples,
    ...states("joined buttons", joined, "pressed", "button:first-child"),
    { title: "joined buttons, none picked", node: <Segmented label="Theme" value={null} options={THEMES} onChange={nothing} /> },
    { title: "joined buttons, disabled", node: <Segmented label="Theme" disabled value="dark" options={THEMES} onChange={nothing} /> },
  ],
};

export const toggle: PieceSamples = {
  piece: "Switch",
  samples: [
    ...states("off", <Switch checked={false} label="Check at launch" onChange={nothing} />),
    ...states("on", <Switch checked label="Assistant" onChange={nothing} />),
    { title: "off, disabled", node: <Switch checked={false} disabled label="Check at launch" onChange={nothing} /> },
    { title: "on, disabled", node: <Switch checked disabled label="Assistant" onChange={nothing} /> },
    { title: "off, with its state", node: <Switch checked={false} showState label="Check at launch" onChange={nothing} /> },
    { title: "on, with its state", node: <Switch checked showState label="Assistant" onChange={nothing} /> },
  ],
};
