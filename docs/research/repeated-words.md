# Repeated words on the screens

Which words repeat on the screens, measured 2026-11-26 over the 185 design frames, for the icon pilot Ken proposed. It sorts each repeat into an icon, a cut, or words kept. Nothing here is decided: a choice goes to [the design decisions](../log/decisions/design.md).

## How it was measured

A scratch script read each frame's visible text, and counted each text and each part of it split at " · ", ". ", and ", ".

- **Per screen** is the most times one frame shows it. A frame draws a few rows, so a real list of 600 services repeats far more.
- **Frames** is how many frames show it at all.
- **What it leaves out.** The shell's sidebar and status bar, which `shell.js` draws, and the gallery.

## The rules it meets

Two rules in [design-system.md](../design/design-system.md) hold the words today.

- **Labels.** An icon goes next to a label, and does not replace a label the everyday user needs.
- **Statuses.** A status is always an icon and a word, and color only supports them.

## Repeats an icon could carry

Each is a small fixed set of meanings, shown on many rows of one list.

| Words | Per screen | Frames | Where |
| --- | --- | --- | --- |
| A row's guide: "No guide yet", "Your own guide", "A guide was found, not checked yet", "Guide flagged as wrong" | 22 | 21 | Checklist rows, after the mail kinds |
| A suggested task: "Change email suggested", "Unsubscribe suggested" | 7 and 6 | 19 and 20 | Checklist rows |
| Where a category came from: "From our list", "From your mail", "Suggested by the assistant" | new | 3 | Checklist rows and the open service |
| A request's kind: "A copy of my data", "Delete my data" | 6 and 3 | 19 and 10 | Downlink's request list |
| A score's reasons: "account", "bills", "you wrote", "active" | new | 3 | Checklist rows |

## Repeats that can go

The screen already says these once, so the row need not.

| Words | Per screen | Why it can go |
| --- | --- | --- |
| "To do" on every checklist row | 24 | The status filter already says To do; show a row's status only under All statuses |
| "No guide" on every Find new row | 4 | Having no guide is why the row is listed; say only what is missing |
| The category beside each Find new row, inside its group | 4 | The group's heading says it |
| "about" before each Find new estimate | 4 | "Estimates are per service" heads the column |
| Price, Storage, Encryption, Own domain, Paid plans, No ads on each provider card | 5 each | A comparison could name them once, as row headings |
| "Change email suggested" where the category suggests it anyway | 7 | Only a suggestion that differs from the category's needs a tag |

## Repeats that keep their words

| Words | Per screen | Why |
| --- | --- | --- |
| Statuses: Not started, Done, Not sent, In progress | 16, 6, 5, 2 | The statuses rule above |
| Actions: Remove, Open, Connect, Write a guide | 3 to 6 | An action named only by an icon is a guess |
| Money and what is sent: each estimate, "never your mail" | 4 | The words are the promise |
| The help strips' sentences | 1 | Each is said once, and they are where a legend would sit |
