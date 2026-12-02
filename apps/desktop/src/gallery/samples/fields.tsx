import { DateField, FormRow, Button, SearchField, TextArea, TextField } from "@freeorbit/ui-kit";

import { nothing, type PieceSamples } from "../types.ts";

export const field: PieceSamples = {
  piece: "Field",
  samples: [
    { title: "text field", node: <TextField aria-label="Server" defaultValue="imap.fastmail.com" /> },
    { title: "text field, hover", node: <TextField aria-label="Server" defaultValue="imap.fastmail.com" />, show: ["", "hover"] },
    { title: "text field, focus", node: <TextField aria-label="Server" defaultValue="imap.fastmail.com" />, show: ["", "focus"] },
    { title: "nothing typed", node: <TextField aria-label="Server" placeholder="imap.example.com" /> },
    { title: "small", node: <TextField size="small" aria-label="Count" defaultValue="412" /> },
    { title: "refused", node: <TextField invalid aria-label="New address" defaultValue="you@" /> },
    { title: "refused, focus", node: <TextField invalid aria-label="New address" defaultValue="you@" />, show: ["", "focus"] },
    { title: "disabled", node: <TextField disabled aria-label="Server" defaultValue="imap.fastmail.com" /> },
    { title: "text box", node: <TextArea aria-label="Your note" defaultValue="Open Settings, then Email." /> },
    { title: "text box, refused", node: <TextArea invalid aria-label="Your note" defaultValue="Open" /> },
    { title: "text box, disabled", node: <TextArea disabled aria-label="Your note" defaultValue="Open Settings, then Email." /> },
    { title: "letter", node: <TextArea look="letter" aria-label="Letter" defaultValue="Dear Privacy team, I am asking for a copy of my data." /> },
  ],
};

const search = <SearchField value="" onChange={nothing} label="Search by name or domain" />;

export const searchField: PieceSamples = {
  piece: "SearchField",
  samples: [
    { title: "empty", node: search },
    { title: "hover", node: search, show: ["", "hover"] },
    { title: "focus", node: search, show: ["", "focus"] },
    { title: "holding text", node: <SearchField value="bright" onChange={nothing} label="Search by name or domain" /> },
    { title: "its clear, focus", node: <SearchField value="bright" onChange={nothing} label="Search by name or domain" />, show: ["button", "focus"] },
    { title: "its clear, hover", node: <SearchField value="bright" onChange={nothing} label="Search by name or domain" />, show: ["button", "hover"] },
  ],
};

const day = <DateField label="Sent on" value="2026-10-18" onChange={nothing} />;

export const dateField: PieceSamples = {
  piece: "DateField",
  samples: [
    { title: "a day", node: day },
    { title: "its button, hover", node: day, show: ["button", "hover"] },
    { title: "its button, focus", node: day, show: ["button", "focus"] },
    { title: "field, hover", node: day, show: ["input", "hover"] },
    { title: "field, focus", node: day, show: ["input", "focus"] },
    { title: "nothing picked", node: <DateField label="Answered on" value="" onChange={nothing} /> },
    { title: "disabled", node: <DateField label="Closed on" disabled value="2026-10-18" onChange={nothing} /> },
    { title: "refused", node: <DateField label="Asked on" value="2026-10-18" onChange={nothing} />, act: [{ type: ["input", "someday"] }] },
  ],
};

const dated = (label: string) => <DateField label={label} value="2026-10-18" min="2026-10-05" max="2026-10-28" onChange={nothing} />;

export const calendar: PieceSamples = {
  piece: "DateField",
  samples: [
    { title: "calendar, open", node: dated("Opened on"), act: [{ click: "button" }], box: { height: 310 } },
    { title: "calendar, a day hover", node: dated("Hover on"), act: [{ click: "button" }], show: ['[role="grid"] button:not(:disabled)', "hover"], box: { height: 310 } },
    { title: "calendar, a day pressed", node: dated("Pressed on"), act: [{ click: "button" }], show: ['[role="grid"] button:not(:disabled)', "pressed"], box: { height: 310 } },
    { title: "calendar, focus", node: dated("Focus on"), act: [{ click: "button" }], show: ['[role="grid"]', "focus"], box: { height: 310 } },
    { title: "calendar, month arrow hover", node: dated("Arrow on"), act: [{ click: "button" }], show: ['[aria-label="Next month"]', "hover"], box: { height: 310 } },
    { title: "calendar, month arrow pressed", node: dated("Arrow pressed on"), act: [{ click: "button" }], show: ['[aria-label="Next month"]', "pressed"], box: { height: 310 } },
    { title: "calendar, month arrow focus", node: dated("Arrow focus on"), act: [{ click: "button" }], show: ['[aria-label="Next month"]', "focus"], box: { height: 310 } },
  ],
};

export const formRow: PieceSamples = {
  piece: "FormRow",
  samples: [
    {
      title: "a setting with its note",
      span: 2,
      node: (
        <FormRow label="Data folder" note="38 MB used.">
          <TextField aria-label="Data folder" defaultValue="~/Freeorbit" />
          <Button>Change</Button>
        </FormRow>
      ),
    },
    {
      title: "off, waiting on another setting",
      span: 2,
      node: (
        <FormRow label="Model" note="Turn the assistant on first." off>
          <span>None chosen</span>
        </FormRow>
      ),
    },
    {
      title: "stacked, a field over its hint",
      span: 2,
      node: (
        <FormRow label="Your name" htmlFor="sample-name" note="As it is on your account." stack>
          <TextField id="sample-name" defaultValue="Alex Rivera" />
        </FormRow>
      ),
    },
  ],
};
