// The gallery's screens (D-DS-065, D-DS-111): every ui-kit piece in every form
// and state, and the assistant panel's drawn parts (D-DS-112). The static page,
// the app's debug screen, and the snapshot and stale-frame checks read this
// one list, so a piece is added here once.

import { assistantAsk, assistantParts, assistantProposal, assistantTalk } from "./samples/assistant.tsx";
import { buttonForms, buttonMore, buttonSizes } from "./samples/buttons.tsx";
import { icon, infoList, link, listGroup, numberedSteps, releaseNotes, selectableRow, smallParts, table, tooltip } from "./samples/content.tsx";
import { confirmDialog, consequenceList, helpStrip, lines, pill, placeholder, progress, status } from "./samples/feedback.tsx";
import { calendar, dateField, field, formRow, searchField } from "./samples/fields.tsx";
import { guide, guideTabs, overviewBlock, reply } from "./samples/guides.tsx";
import { boxes, frames, groupBox, headers, panes, partLayout, tabs } from "./samples/layout.tsx";
import { cardAndJoined, menu, select, selectOpen, tickAndRadio, toggle } from "./samples/picks.tsx";
import type { Sheet } from "./types.ts";

export const SHEETS: Sheet[] = [
  { id: "buttons", title: "Buttons", pieces: [buttonForms] },
  { id: "buttons-more", title: "Buttons, more forms", pieces: [buttonMore] },
  { id: "button-sizes", title: "Button sizes and rows", pieces: [buttonSizes] },
  { id: "fields", title: "Fields", pieces: [field] },
  { id: "search-and-rows", title: "Search and form rows", pieces: [searchField, formRow] },
  { id: "dates", title: "Dates", pieces: [dateField] },
  { id: "calendar", title: "The calendar", pieces: [calendar] },
  { id: "select", title: "Select", pieces: [select] },
  { id: "select-open", title: "Select, open", pieces: [selectOpen] },
  { id: "ticks", title: "Tick boxes and radios", pieces: [tickAndRadio] },
  { id: "cards", title: "Cards and joined buttons", pieces: [cardAndJoined] },
  { id: "switch", title: "Switch and Menu", pieces: [toggle, menu] },
  { id: "status", title: "Status, pills, and progress", pieces: [status, pill, progress] },
  { id: "lines", title: "Help and lines", pieces: [helpStrip, ...lines] },
  { id: "placeholder", title: "Placeholder", pieces: [placeholder] },
  { id: "dialog", title: "Confirm dialog", pieces: [confirmDialog] },
  { id: "steps", title: "Steps and consequences", pieces: [numberedSteps, consequenceList] },
  { id: "icons", title: "Icons and small parts", pieces: [icon, ...smallParts] },
  { id: "links", title: "Links and tooltips", pieces: [link, tooltip] },
  { id: "rows", title: "Selectable rows", pieces: [selectableRow] },
  { id: "groups", title: "List groups", pieces: [listGroup] },
  { id: "info-lists", title: "Info lists", pieces: [infoList] },
  { id: "release-notes", title: "Release notes", pieces: [releaseNotes] },
  { id: "tables", title: "Tables", pieces: [table] },
  { id: "guide", title: "Guide", pieces: [guide] },
  { id: "guide-tabs", title: "Guide tabs", pieces: [guideTabs] },
  { id: "overview", title: "Overview blocks", pieces: [overviewBlock] },
  { id: "reply", title: "Reply", pieces: [reply] },
  { id: "boxes", title: "Boxes", pieces: [boxes] },
  { id: "group-boxes", title: "Group boxes", pieces: [groupBox] },
  { id: "headers", title: "Headers", pieces: headers },
  { id: "tabs", title: "Page tabs", pieces: [tabs] },
  { id: "part", title: "Part page", pieces: [partLayout] },
  { id: "panes", title: "Panes", pieces: panes },
  { id: "frames", title: "Grids and feet", pieces: frames },
  { id: "assistant", title: "Assistant: the conversation", pieces: [assistantTalk] },
  { id: "assistant-proposal", title: "Assistant: a proposal", pieces: [assistantProposal] },
  { id: "assistant-parts", title: "Assistant: the parts", pieces: [assistantParts] },
  { id: "assistant-ask", title: "Assistant: asking", pieces: [assistantAsk] },
];
