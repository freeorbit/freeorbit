# Downlink test data: Optional AI

Flows: Optional AI. Shared rules and personas are in [core.md](core.md).

## Rules

- Reply text the user pastes for the AI completeness check. This must never be kept. (DR-18; 2026-11-04)
- The AI model is a fake that returns fixed text. A real local model is opt-in and never runs by default. (2026-11-04)
- A fake model answer that names the assistant's checks always includes the "reading, not a ruling" or "not legal advice" line. A test that removes it is negative only. (2026-11-04)

## Datasets

### D15. AI off
Covers: the AI-off line of every story, and the DR-18 to DR-20 intro.
Starts from: `due-within-seven-days`.

Uses the D12 state with AI off and no model files present.

A passing run shows every step from D1 to D14 finishing, and no AI control on any step. Turning AI on and then off returns to the same step with the work unchanged.

### D16. AI assistant, with the fake model
Covers: DR-18, DR-19, DR-20, all lines. This data is only what the assistant is shown.
Starts from: `ai-on-answered-in-part`.

Uses the R6 state from D9, AI on, and the fake model that returns fixed text.
- A1. A pasted reply of about 3,000 characters. It is "SYNTHETIC" company reply text that covers the copy, purposes, and retention, and carries `DLCANARY-D16-1`. The fake answers "answered: copy, purposes, retention. Missing: recipients, source, rights. This is a reading, not a ruling."
- A2. A described reply of one line.
- A3. Empty paste, and a paste of 200,000 characters.
- A4. The suggested prompts for the waiting step. The fake answer says it is not legal advice.
- A5. A reword request "make it friendlier DLCANARY-D16-2". The fake returns a letter that drops the erasure request.
- A6. The fake returns a letter that drops the deadline.
- A7. The fake returns a letter that keeps both.

A passing run shows the following:
- The ticks and the status are unchanged after A1.
- `DLCANARY-D16-1` is nowhere on disk afterwards.
- The reword warning shows before the run, and the reworded letter shows beside the user's own.
- Nothing changes until Use this.
- A5 and A6 each warn before sending. A7 does not.
- "Use the template" stays one click away.

## Journey states

- `ai-on-answered-in-part`. R6 with AI on and the fake model.
